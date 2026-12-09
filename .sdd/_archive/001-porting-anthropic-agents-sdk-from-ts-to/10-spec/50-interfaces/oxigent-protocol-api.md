---
id: "C001-IF-002"
artifact: spec/interface
change: "CHG-001"
phase: 10-spec
status: draft
kind: conventions
---
# C001-IF-002 — `oxigent-protocol` public Rust API (signature sheet)

## §1 Form and rules
- **Form.** Rust has no interface definition language, so the contract is a signature sheet: each
  fenced `rust` block holds syntactically valid Rust items (bodies are `unimplemented!()`), so a
  `syn`-based check in CI can parse every block, and the items map one to one to rustdoc. The JSON
  form of the same types is C001-IF-003; the two must agree (round trip, C001-REQ-0118).
- **Semver.** `oxigent-protocol` carries the semver promise (C001-CON-02, C001-CON-12). Every
  public enum is `#[non_exhaustive]` (C001-REQ-0122); every public struct a consumer only reads is
  `#[non_exhaustive]` so that fields can be added in a minor release.
- **No I/O.** The crate performs no file, network or process I/O (C001-CON-13).
- **Dependencies visible in the API:** `serde` (traits), `serde_json::Value`. Identifier newtypes
  hide the UUID implementation.
- **JSON naming.** Field names are `snake_case`; enum values are the strings listed in C001-IF-003;
  permission modes keep the reference spelling (`acceptEdits`) because settings files share it.
  The other permission values of §6 are `snake_case` in their field names and in their enum
  values, where the reference uses camelCase (Q-permjson-01, defect D-001; table in §6).
- **`None` and `null`** (Q-serdeasbuilt-01, recorded as built by P-01 in Round 19 of the 10-spec
  questions log). `None` fields are omitted on write, except the fields that C001-IF-003 requires
  and allows to be `null`: `parent_tool_use_id` of assistant, user and stream-event messages and
  `status` of the status message, written as `null` when `None`. Absent and `null` fields read as
  `None`.
- **Forward compatibility (C001-REQ-0117).** An unknown message `type` or system `subtype`
  deserialises to an `Unknown` variant holding the raw JSON; an unknown content block to
  `ContentBlock::Unknown` or `UserContentBlock::Unknown`; an unknown string value of an open enum
  to its `Other(String)` variant. Deserialisation is hand-written (two-step parse of `type` and
  `subtype`), not `#[serde(other)]`, which would drop the payload (C001-R-002 §F).
- **Unknown fields** (C001-REQ-0118; Q-serdeasbuilt-01, recorded as built):
  - **Kept** on the message-level structs, every message struct of §3 to §5 (`AssistantMessage`,
    `UserMessage`, `StreamEventMessage`, the six system messages of §4, `ResultMessage`) and the
    API messages `ApiAssistantMessage` and `ApiUserMessage`: they are held in a private field and
    written back unchanged, so they round-trip.
  - **Dropped** on read inside content blocks of a known type and in `Usage`, `ModelUsage`, `ImageSource`,
    `ToolResultBlock`, `CompactMetadata` and `PermissionDenial`, whose public shapes leave no room
    for them.
  - **Unknown content items.** `ToolResultContent` has no unknown variant: a `tool_result` block
    holding a content item that is neither text nor a base64 image, and an `image` block whose
    source type is not `base64`, read as `UserContentBlock::Unknown` holding the whole block, so
    their JSON round-trips.
  - A message the runtime produces itself carries no unknown field, so it validates against
    C001-IF-003.
- **Errors** (Q-errscope-01, answered by P-01 in Round 17 of the 10-spec questions log; defect
  D-003). The fallible items of this crate return its own error types: `IdParseError` (§2),
  `ProtocolError` (§3), `RuleParseError` (§6). They stay in `oxigent-protocol`, which cannot name
  `oxigent::Error` because dependencies point from the facade to this crate (C001-CON-13,
  C001-CON-12). `ProtocolError` and `RuleParseError` convert into `oxigent::Error` with `From`;
  the one-error-enum rule of C001-REQ-0144 applies to the functions of `oxigent` (C001-IF-001
  §13).
- **Reference version.** `REFERENCE_SDK_VERSION` cites the ported TypeScript SDK (C001-CON-03).

## §2 Identifiers and versions
```rust
pub const SCHEMA_VERSION: u32 = 1;
pub const REFERENCE_SDK_VERSION: &str = "0.3.332";

/// Session identifier: UUID version 4, lowercase hyphenated text form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionId(Inner);

/// Message identifier, unique within a session (C001-REQ-0120).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageId(Inner);

impl SessionId {
    pub fn new_random() -> Self { unimplemented!() }
}
impl MessageId {
    pub fn new_random() -> Self { unimplemented!() }
}
impl std::str::FromStr for SessionId {
    type Err = IdParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> { unimplemented!() }
}
impl std::str::FromStr for MessageId {
    type Err = IdParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> { unimplemented!() }
}
impl std::fmt::Display for SessionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}
impl std::fmt::Display for MessageId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct IdParseError { pub input: String }
```

## §3 Messages
```rust
/// One message of a session's stream (C001-REQ-0116). JSON tag: "type".
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Message {
    Assistant(AssistantMessage),
    User(UserMessage),
    System(SystemMessage),
    StreamEvent(StreamEventMessage),
    Result(ResultMessage),
    /// Unknown "type": raw JSON kept for round trip (C001-REQ-0117).
    Unknown(UnknownMessage),
}

impl Message {
    pub fn session_id(&self) -> Option<SessionId> { unimplemented!() }
    pub fn uuid(&self) -> Option<MessageId> { unimplemented!() }
    pub fn to_json(&self) -> serde_json::Value { unimplemented!() }
    /// Errors only when the JSON is not an object, has no string "type",
    /// or a known type has a known field of the wrong shape.
    pub fn from_json(value: serde_json::Value) -> Result<Message, ProtocolError> { unimplemented!() }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UnknownMessage { pub raw: serde_json::Value }

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ProtocolError { pub reason: String }

/// One content block of one model response (C001-REQ-0121).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AssistantMessage {
    pub uuid: MessageId,
    pub session_id: SessionId,
    pub message: ApiAssistantMessage,
    /// Always None in CHG-001 (no subagents).
    pub parent_tool_use_id: Option<String>,
    /// Set on the message that reports a failed request (C001-REQ-0224).
    pub error: Option<AssistantErrorCategory>,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ApiAssistantMessage {
    /// API message ID shared by every block of one response.
    pub id: String,
    pub model: String,
    /// Exactly one block; empty only on an error message.
    pub content: Vec<ContentBlock>,
    pub stop_reason: Option<StopReason>,
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ContentBlock {
    Text { text: String },
    Thinking { thinking: String, signature: String },
    RedactedThinking { data: String },
    ToolUse { id: String, name: String, input: serde_json::Value },
    Unknown(serde_json::Value),
}

/// Tool results and synthetic user content produced by the runtime.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UserMessage {
    pub uuid: MessageId,
    pub session_id: SessionId,
    pub message: ApiUserMessage,
    pub parent_tool_use_id: Option<String>,
    /// True when the runtime wrote the content (interrupted-call results, C001-REQ-0138).
    pub is_synthetic: bool,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ApiUserMessage { pub content: Vec<UserContentBlock> }

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum UserContentBlock {
    Text { text: String },
    Image { source: ImageSource },
    ToolResult(ToolResultBlock),
    Unknown(serde_json::Value),
}

/// Base64 image; media types image/png, image/jpeg, image/gif, image/webp (C001-REQ-0115).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ImageSource { pub media_type: String, pub data: String }

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ToolResultBlock {
    pub tool_use_id: String,
    pub content: Vec<ToolResultContent>,
    pub is_error: bool,
    /// SDK-side classification; never sent to the Messages API (C001-REQ-0523).
    pub error_kind: Option<ToolErrorKind>,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ToolResultContent {
    Text { text: String },
    Image { source: ImageSource },
}

/// Classification of an error tool result; codes ERR-TOOL-nnn in errors.md.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ToolErrorKind {
    ShellNotFound,
    InvalidInput,
    Unavailable,
    PermissionDenied,
    Interrupted,
    Timeout,
    HandlerFailed,
    HandlerPanicked,
    NotFound,
    IsDirectory,
    BinaryFile,
    TooLarge,
    EncodingUnsupported,
    NoMatch,
    AmbiguousMatch,
    NoChange,
    ReadRequired,
    InvalidPattern,
    CommandFailed,
    NetworkFailure,
    HttpStatus,
    UnsupportedMediaType,
    UrlRejected,
    LimitReached,
    ServerToolUnavailable,
    Other(String),
}

/// Raw Messages API stream event (C001-REQ-0123); payload kept as JSON.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StreamEventMessage {
    pub uuid: MessageId,
    pub session_id: SessionId,
    pub event: serde_json::Value,
    pub parent_tool_use_id: Option<String>,
}

impl StreamEventMessage {
    /// Value of event["type"], e.g. "content_block_delta".
    pub fn event_type(&self) -> Option<&str> { unimplemented!() }
}
```

## §4 System messages
```rust
/// JSON: "type": "system" with tag "subtype".
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum SystemMessage {
    Init(InitMessage),
    Status(StatusMessage),
    CompactBoundary(CompactBoundaryMessage),
    ApiRetry(ApiRetryMessage),
    PermissionDenied(PermissionDeniedMessage),
    Informational(InformationalMessage),
    /// Unknown "subtype": raw JSON (C001-REQ-0117).
    Unknown(UnknownMessage),
}

/// First message of every session (C001-REQ-0119).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct InitMessage {
    pub uuid: MessageId,
    pub session_id: SessionId,
    pub cwd: String,
    pub model: String,
    pub permission_mode: PermissionMode,
    pub tools: Vec<String>,
    pub credential_source: CredentialSource,
    pub oxigent_version: String,
}

/// Status change (C001-REQ-1004): `status: Some(Compacting)` while compacting; `status: None`
/// on a message without `permission_mode` clears "compacting".
/// Permission-mode change (C001-REQ-0712; Q-modechangemsg-01): reported only by this message,
/// with `permission_mode` holding the new mode and `status: None` (written as `null`); no other
/// subtype reports a mode change.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StatusMessage {
    pub uuid: MessageId,
    pub session_id: SessionId,
    pub status: Option<Status>,
    pub permission_mode: Option<PermissionMode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Status { Compacting, Other(String) }

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CompactBoundaryMessage {
    pub uuid: MessageId,
    pub session_id: SessionId,
    pub compact_metadata: CompactMetadata,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CompactMetadata { pub trigger: CompactTrigger, pub pre_tokens: u64 }

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CompactTrigger { Auto, Manual, Other(String) }

/// Scheduled retry (C001-REQ-0222).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ApiRetryMessage {
    pub uuid: MessageId,
    pub session_id: SessionId,
    pub attempt: u32,
    pub max_retries: u32,
    pub retry_delay_ms: u64,
    pub error_status: Option<u16>,
    pub error: AssistantErrorCategory,
}

/// Denied tool call (C001-REQ-0765).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PermissionDeniedMessage {
    pub uuid: MessageId,
    pub session_id: SessionId,
    pub tool_name: String,
    pub tool_use_id: String,
    pub tool_input: serde_json::Value,
    pub reason: String,
}

/// Informational notice, e.g. tag "settings_not_in_effect" with the withheld keys (C001-REQ-0833).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct InformationalMessage {
    pub uuid: MessageId,
    pub session_id: SessionId,
    pub level: InfoLevel,
    pub content: String,
    pub tag: Option<String>,
    pub keys: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InfoLevel { Info, Warning, Other(String) }
```

## §5 Result message and value enums
```rust
/// Ends every turn that is not cancelled (C001-REQ-0127, C001-REQ-0128).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResultMessage {
    pub uuid: MessageId,
    pub session_id: SessionId,
    pub subtype: ResultSubtype,
    pub is_error: bool,
    pub terminal_reason: Option<TerminalReason>,
    pub stop_reason: Option<StopReason>,
    /// Subtype success only.
    pub result: Option<String>,
    /// Error subtypes only; empty otherwise.
    pub errors: Vec<String>,
    pub api_error_status: Option<u16>,
    pub duration_ms: u64,
    pub duration_api_ms: u64,
    /// Number of model requests of the turn (reference field name kept).
    pub num_turns: u32,
    pub usage: Usage,
    pub model_usage: std::collections::BTreeMap<String, ModelUsage>,
    pub total_cost_usd: f64,
    pub permission_denials: Vec<PermissionDenial>,
    pub user_message_uuids: Vec<MessageId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ResultSubtype { Success, ErrorMaxTurns, ErrorMaxBudgetUsd, ErrorDuringExecution, Other(String) }

impl ResultSubtype {
    pub fn is_error_subtype(&self) -> bool { unimplemented!() }
}

/// C001-REQ-0130: the nine values produced in CHG-001; others read as Other.
/// Subtype produced with each (C001-IF-003 enforces it): Completed → Success (is_error false);
/// ApiError → Success with is_error true (C001-REQ-0225, C001-REQ-1015); MaxTurns →
/// ErrorMaxTurns; BudgetExhausted → ErrorMaxBudgetUsd; AbortedStreaming, AbortedTools,
/// TurnSetupFailed, PromptTooLong, RapidRefillBreaker → ErrorDuringExecution with an errors
/// list (C001-REQ-0137, C001-REQ-0145, C001-REQ-1013, C001-REQ-1014). No terminal reason →
/// ErrorDuringExecution (C001-REQ-0110, C001-REQ-0145).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TerminalReason {
    Completed,
    MaxTurns,
    BudgetExhausted,
    AbortedStreaming,
    AbortedTools,
    ApiError,
    TurnSetupFailed,
    PromptTooLong,
    RapidRefillBreaker,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StopReason {
    EndTurn,
    ToolUse,
    MaxTokens,
    StopSequence,
    PauseTurn,
    Refusal,
    ModelContextWindowExceeded,
    Other(String),
}

/// F-07 error categories; mapping from HTTP status in errors.md §3.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AssistantErrorCategory {
    AuthenticationFailed,
    OauthOrgNotAllowed,
    AccountOnHold,
    BillingError,
    RateLimit,
    Overloaded,
    InvalidRequest,
    ModelNotFound,
    ServerError,
    MaxOutputTokens,
    CloudCredentialError,
    Unknown,
    Other(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_input_tokens: u64,
    pub cache_creation_input_tokens: u64,
    pub web_search_requests: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct ModelUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_input_tokens: u64,
    pub cache_creation_input_tokens: u64,
    pub web_search_requests: u64,
    pub cost_usd: f64,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PermissionDenial {
    pub tool_name: String,
    pub tool_use_id: String,
    pub tool_input: serde_json::Value,
    pub reason: String,
}

/// C001-REQ-0203 order; JSON values in C001-IF-003.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CredentialSource {
    BearerTokenOption,
    ApiKeyOption,
    KeyHelperOption,
    EnvAuthToken,
    EnvApiKey,
    SettingsApiKeyHelper,
    Other(String),
}
```

## §6 Permission values
```rust
/// C001-REQ-0701. JSON: "default", "acceptEdits", "dontAsk", "bypassPermissions".
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PermissionMode { Default, AcceptEdits, DontAsk, BypassPermissions, Other(String) }

/// JSON: "allow", "ask", "deny".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RuleBehavior { Allow, Ask, Deny }

/// `Tool` or `Tool(specifier)`; grammar in C001-IF-011 §2.
/// JSON: {"tool_name": "Bash", "specifier": "npm test"}; "specifier" left out for a bare rule.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PermissionRule { tool_name: String, specifier: Option<String> }

impl PermissionRule {
    pub fn tool_name(&self) -> &str { unimplemented!() }
    pub fn specifier(&self) -> Option<&str> { unimplemented!() }
}
impl std::str::FromStr for PermissionRule {
    type Err = RuleParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> { unimplemented!() }
}
impl std::fmt::Display for PermissionRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RuleParseError { pub rule: String, pub reason: String }

/// C001-REQ-0757. JSON: one object holding the fields of `kind`, tagged by "type", and "destination".
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PermissionUpdate { pub kind: PermissionUpdateKind, pub destination: UpdateDestination }

impl PermissionUpdate {
    pub fn new(kind: PermissionUpdateKind, destination: UpdateDestination) -> Self { unimplemented!() }
    /// Rules and directories counted as entries (C001-REQ-0762).
    pub fn entry_count(&self) -> usize { unimplemented!() }
}

/// JSON "type": "add_rules", "replace_rules", "remove_rules", "set_mode", "add_directories",
/// "remove_directories".
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PermissionUpdateKind {
    AddRules { behavior: RuleBehavior, rules: Vec<PermissionRule> },
    ReplaceRules { behavior: RuleBehavior, rules: Vec<PermissionRule> },
    RemoveRules { behavior: RuleBehavior, rules: Vec<PermissionRule> },
    SetMode { mode: PermissionMode },
    AddDirectories { directories: Vec<std::path::PathBuf> },
    RemoveDirectories { directories: Vec<std::path::PathBuf> },
}

/// JSON: "session", "project_settings", "local_settings", "user_settings".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UpdateDestination { Session, Project, Local, User }
```

**JSON form of the permission values** (Q-permjson-01, answered by P-01 in Round 15 of the
10-spec questions log, "snake_case everywhere"; defect D-001, found by C001-T-007). The schemas
are the C001-IF-003 `$defs` `RuleBehavior`, `PermissionRule`, `UpdateDestination` and
`PermissionUpdate`; no message of schema version 1 carries these values. Spelling:

| Rust | JSON (C001-IF-003) | Reference SDK spelling (parity) |
|---|---|---|
| `PermissionRule` fields `tool_name`, `specifier` | `"tool_name"`, `"specifier"` | `toolName`, `ruleContent` |
| `RuleBehavior::{Allow, Ask, Deny}` | `"allow"`, `"ask"`, `"deny"` | same |
| `PermissionUpdate` tag of `kind` | `"type"` | `type` |
| `PermissionUpdateKind::{AddRules, ReplaceRules, RemoveRules}` | `"add_rules"`, `"replace_rules"`, `"remove_rules"` | `addRules`, `replaceRules`, `removeRules` |
| `PermissionUpdateKind::SetMode` | `"set_mode"` | `setMode` |
| `PermissionUpdateKind::{AddDirectories, RemoveDirectories}` | `"add_directories"`, `"remove_directories"` | `addDirectories`, `removeDirectories` |
| fields `behavior`, `rules`, `mode`, `directories`, `destination` | same names | same names |
| `UpdateDestination::{Session, Project, Local, User}` | `"session"`, `"project_settings"`, `"local_settings"`, `"user_settings"` | `session`, `projectSettings`, `localSettings`, `userSettings`; the reference's `cliArg` has no counterpart |

- The `mode` of a `set_mode` update is a `PermissionMode` and keeps its reference spelling (§1).
- `RuleBehavior`, `UpdateDestination` and `PermissionUpdateKind` are closed: an unknown value or
  `type` fails deserialisation. They remain `#[non_exhaustive]`, so a minor release can add a
  value, which older readers then reject.
- Reading a `PermissionRule` checks `tool_name` against the tool-name production of
  C001-IF-011 §2 and requires a present `specifier` to be non-empty, so the JSON form accepts the
  same rules as `FromStr`. Settings files and CLI options keep the text form of C001-IF-011 §2.
- A directory of an `add_directories` or `remove_directories` update is written as text; a path
  that is not valid Unicode fails serialisation.

## §7 Diagnostics values
```rust
/// Diagnostic record (C001-REQ-0151); delivery mechanism in C001-IF-001 §12.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Diagnostic {
    pub level: DiagnosticLevel,
    pub message: String,
    /// Stable dotted code, e.g. "settings.invalid_entry"; list in errors.md §5.
    /// Text, so that a code a later version adds still reaches an older reader.
    pub code: Option<String>,
    pub session_id: Option<SessionId>,
}

impl Diagnostic {
    /// A record without code and session.
    pub fn new(level: DiagnosticLevel, message: impl Into<String>) -> Self { unimplemented!() }
    /// Sets `code` to the dotted text of `code`.
    pub fn with_code(self, code: DiagnosticCode) -> Self { unimplemented!() }
    pub fn with_session_id(self, session_id: SessionId) -> Self { unimplemented!() }
    /// `code` as a `DiagnosticCode`; None when absent or unknown to this version.
    pub fn known_code(&self) -> Option<DiagnosticCode> { unimplemented!() }
}

/// From the most to the least severe; Display: "error", "warning", "info", "debug", "trace".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DiagnosticLevel { Error, Warning, Info, Debug, Trace }

impl std::fmt::Display for DiagnosticLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}

/// The diagnostic codes of errors.md §5, in catalogue order (Q-serdeasbuilt-01).
/// Closed in this version; `#[non_exhaustive]`, so a minor release can add a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiagnosticCode {
    SettingsInvalidEntry,       // "settings.invalid_entry", ERR-DIAG-001
    SettingsInvalidFile,        // "settings.invalid_file", ERR-DIAG-002
    SettingsReloadFailed,       // "settings.reload_failed", ERR-DIAG-003
    SettingsBypassIgnored,      // "settings.bypass_ignored", ERR-DIAG-004
    PermissionsAllowGlobIgnored, // "permissions.allow_glob_ignored", ERR-DIAG-005
    PermissionsRuleNeverMatches, // "permissions.rule_never_matches", ERR-DIAG-006
    PermissionsSaveFailed,      // "permissions.save_failed", ERR-DIAG-007
    TrustHandlerFailed,         // "trust.handler_failed", ERR-DIAG-008
    AuthKeyHelperSlow,          // "auth.key_helper_slow", ERR-DIAG-009
    ModelUnsupportedParameter,  // "model.unsupported_parameter", ERR-DIAG-010
    ModelPriceMissing,          // "model.price_missing", ERR-DIAG-011
    BashGitBashMissing,         // "bash.git_bash_missing", ERR-DIAG-012
    ContextFileUnreadable,      // "context.file_unreadable", ERR-DIAG-013
    SessionBypassNotRestored,   // "session.bypass_not_restored", ERR-DIAG-014
    SessionCwdRestored,         // "session.cwd_restored", ERR-DIAG-015
    SessionTranscriptUnreadable, // "session.transcript_unreadable", ERR-DIAG-016
}

impl DiagnosticCode {
    /// Every code, in catalogue order.
    pub const ALL: &'static [DiagnosticCode] = unimplemented!();
    /// The dotted code, e.g. "settings.invalid_entry".
    pub const fn as_str(self) -> &'static str { unimplemented!() }
    /// The errors.md entry, e.g. "ERR-DIAG-001".
    pub const fn catalogue_id(self) -> &'static str { unimplemented!() }
    /// The code of a dotted text; None for a text this version does not know.
    pub fn from_code(code: &str) -> Option<Self> { unimplemented!() }
}

/// The dotted code, as `as_str`.
impl std::fmt::Display for DiagnosticCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unimplemented!() }
}
```

**Text and serde form of the §7 values** (Q-serdeasbuilt-01, recorded as built). The §7 values
implement no `serde` trait in schema version 1 (§8 covers §2 to §6): no message or record of
C001-IF-003 or C001-IF-009 carries a diagnostic, which reaches the application in process through
the `DiagnosticSink` (C001-IF-001 §12) and the CLI app's user as a `warning:` line (C001-IF-004).
Their stable form is text: the `Display` names of `DiagnosticLevel` above, and for
`DiagnosticCode` the dotted code of `as_str` and `Display`, read back with `from_code`.
`Diagnostic::code` keeps that text, and `known_code()` maps it to the enum.

## §8 Trait implementations
Every type of §2 to §6 implements `serde::Serialize` and `serde::Deserialize` in the JSON form of
C001-IF-003 (for the permission values, the `$defs` named in §6), `Clone`, `Debug` and `PartialEq`; every type is `Send + Sync + 'static`. `Debug` of
messages prints content as is: messages carry no secret by C001-INV-13.
