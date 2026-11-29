//! System messages (C001-IF-002 §4) and the credential source the init message carries (§5).
//!
//! JSON: `"type": "system"` with the tag `"subtype"`. An unknown subtype deserialises to
//! [`SystemMessage::Unknown`] holding the raw JSON (C001-REQ-0117). Unknown fields of a known
//! subtype are kept and written back unchanged (C001-REQ-0118).

use serde_json::{Map, Value};

use crate::json::{
    FromJson, Nullable, Reader, ToJson, Writer, open_string_enum, serde_via_json, str_field,
};
use crate::{
    AssistantErrorCategory, MessageId, PermissionMode, ProtocolError, SessionId, UnknownMessage,
};

/// JSON: "type": "system" with tag "subtype".
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{Message, SystemMessage};
/// use serde_json::json;
///
/// let fixture = json!({
///     "type": "system",
///     "subtype": "future_subtype",
///     "uuid": "u1",
///     "session_id": "s1"
/// });
/// let message = Message::from_json(fixture.clone())?;
/// let Message::System(SystemMessage::Unknown(unknown)) = &message else { panic!("{message:?}") };
/// assert_eq!(unknown.raw, fixture);
/// assert_eq!(message.to_json(), fixture);
/// # Ok::<(), oxigent_protocol::ProtocolError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum SystemMessage {
    /// Subtype `init`: the first message of every session.
    Init(InitMessage),
    /// Subtype `status`: a status or permission-mode change.
    Status(StatusMessage),
    /// Subtype `compact_boundary`: the history was compacted.
    CompactBoundary(CompactBoundaryMessage),
    /// Subtype `api_retry`: a model request will be retried.
    ApiRetry(ApiRetryMessage),
    /// Subtype `permission_denied`: a tool call was denied.
    PermissionDenied(PermissionDeniedMessage),
    /// Subtype `informational`: a notice for the application.
    Informational(InformationalMessage),
    /// Unknown "subtype": raw JSON (C001-REQ-0117).
    Unknown(UnknownMessage),
    /// Semver probe of the downstream-compatibility suite C001-TC-001; never in a normal build.
    #[cfg(oxigent_semver_probe)]
    #[doc(hidden)]
    SemverProbe,
}

/// First message of every session (C001-REQ-0119).
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{CredentialSource, InitMessage, MessageId, PermissionMode, SessionId};
///
/// let mut init = InitMessage::new(
///     MessageId::new_random(),
///     SessionId::new_random(),
///     "/home/me/proj",
///     "claude-sonnet-4-5",
///     PermissionMode::Default,
///     CredentialSource::ApiKeyOption,
///     "0.1.0",
/// );
/// init.tools = vec!["Read".to_owned(), "echo".to_owned()];
/// let json = serde_json::to_value(&init)?;
/// assert_eq!(json["subtype"], "init");
/// assert_eq!(json["credential_source"], "option:api_key");
/// assert_eq!(serde_json::from_value::<InitMessage>(json)?, init);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct InitMessage {
    /// Message ID.
    pub uuid: MessageId,
    /// Session ID.
    pub session_id: SessionId,
    /// Working directory of the session.
    pub cwd: String,
    /// Model ID.
    pub model: String,
    /// Permission mode at the start of the session.
    pub permission_mode: PermissionMode,
    /// Names of the tools available to the model.
    pub tools: Vec<String>,
    /// Where the credential came from.
    pub credential_source: CredentialSource,
    /// Version of the `oxigent` crate.
    pub oxigent_version: String,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl InitMessage {
    /// An init message without tools.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{CredentialSource, InitMessage, MessageId, PermissionMode, SessionId};
    ///
    /// let init = InitMessage::new(
    ///     MessageId::new_random(),
    ///     SessionId::new_random(),
    ///     "/tmp",
    ///     "claude-haiku-4-5",
    ///     PermissionMode::DontAsk,
    ///     CredentialSource::EnvApiKey,
    ///     "0.1.0",
    /// );
    /// assert!(init.tools.is_empty());
    /// ```
    #[must_use]
    pub fn new(
        uuid: MessageId,
        session_id: SessionId,
        cwd: impl Into<String>,
        model: impl Into<String>,
        permission_mode: PermissionMode,
        credential_source: CredentialSource,
        oxigent_version: impl Into<String>,
    ) -> Self {
        Self {
            uuid,
            session_id,
            cwd: cwd.into(),
            model: model.into(),
            permission_mode,
            tools: Vec::new(),
            credential_source,
            oxigent_version: oxigent_version.into(),
            extra: Map::new(),
        }
    }
}

/// Status change (C001-REQ-0712, C001-REQ-1004). `status: None` clears "compacting".
///
/// JSON: `status` is always written, `null` when `None`; `permission_mode` is omitted when `None`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{MessageId, SessionId, Status, StatusMessage};
///
/// let status = StatusMessage::new(MessageId::new_random(), SessionId::new_random(), None);
/// let json = serde_json::to_value(&status)?;
/// assert!(json["status"].is_null());
/// assert!(json.get("permission_mode").is_none());
/// assert_eq!(serde_json::from_value::<StatusMessage>(json)?, status);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StatusMessage {
    /// Message ID.
    pub uuid: MessageId,
    /// Session ID.
    pub session_id: SessionId,
    /// The new status; `None` clears the previous one.
    pub status: Option<Status>,
    /// The new permission mode, when it changed.
    pub permission_mode: Option<PermissionMode>,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl StatusMessage {
    /// A status message without a permission-mode change.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{MessageId, SessionId, Status, StatusMessage};
    ///
    /// let status = StatusMessage::new(
    ///     MessageId::new_random(),
    ///     SessionId::new_random(),
    ///     Some(Status::Compacting),
    /// );
    /// assert_eq!(status.permission_mode, None);
    /// ```
    #[must_use]
    pub fn new(uuid: MessageId, session_id: SessionId, status: Option<Status>) -> Self {
        Self {
            uuid,
            session_id,
            status,
            permission_mode: None,
            extra: Map::new(),
        }
    }
}

/// Status of a session.
///
/// JSON: `"compacting"`; any other string reads as [`Status::Other`].
///
/// # Examples
///
/// ```
/// use oxigent_protocol::Status;
///
/// assert_eq!(serde_json::to_value(Status::Compacting)?, "compacting");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Status {
    /// The history is being compacted (`compacting`).
    Compacting,
    /// A status this version does not know; holds its JSON string.
    Other(String),
}

/// The history was compacted.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{CompactBoundaryMessage, CompactMetadata, CompactTrigger, MessageId, SessionId};
///
/// let boundary = CompactBoundaryMessage::new(
///     MessageId::new_random(),
///     SessionId::new_random(),
///     CompactMetadata::new(CompactTrigger::Auto, 150_000),
/// );
/// let json = serde_json::to_value(&boundary)?;
/// assert_eq!(json["compact_metadata"]["trigger"], "auto");
/// assert_eq!(serde_json::from_value::<CompactBoundaryMessage>(json)?, boundary);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CompactBoundaryMessage {
    /// Message ID.
    pub uuid: MessageId,
    /// Session ID.
    pub session_id: SessionId,
    /// What triggered the compaction and the token count before it.
    pub compact_metadata: CompactMetadata,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl CompactBoundaryMessage {
    /// A compact-boundary message.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{CompactBoundaryMessage, CompactMetadata, CompactTrigger, MessageId, SessionId};
    ///
    /// let metadata = CompactMetadata::new(CompactTrigger::Manual, 9_000);
    /// let boundary =
    ///     CompactBoundaryMessage::new(MessageId::new_random(), SessionId::new_random(), metadata.clone());
    /// assert_eq!(boundary.compact_metadata, metadata);
    /// ```
    #[must_use]
    pub fn new(uuid: MessageId, session_id: SessionId, compact_metadata: CompactMetadata) -> Self {
        Self {
            uuid,
            session_id,
            compact_metadata,
            extra: Map::new(),
        }
    }
}

/// What triggered a compaction and the token count before it.
///
/// JSON: `{"trigger": …, "pre_tokens": …}`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{CompactMetadata, CompactTrigger};
///
/// let metadata = CompactMetadata::new(CompactTrigger::Auto, 1_000);
/// let json = serde_json::to_value(&metadata)?;
/// assert_eq!(json, serde_json::json!({"trigger": "auto", "pre_tokens": 1000}));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CompactMetadata {
    /// What triggered the compaction.
    pub trigger: CompactTrigger,
    /// Token count of the history before the compaction.
    pub pre_tokens: u64,
}

impl CompactMetadata {
    /// Compaction metadata.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{CompactMetadata, CompactTrigger};
    ///
    /// let metadata = CompactMetadata::new(CompactTrigger::Manual, 42);
    /// assert_eq!(metadata.pre_tokens, 42);
    /// ```
    #[must_use]
    pub fn new(trigger: CompactTrigger, pre_tokens: u64) -> Self {
        Self {
            trigger,
            pre_tokens,
        }
    }
}

/// What triggered a compaction.
///
/// JSON: `"auto"`, `"manual"`; any other string reads as [`CompactTrigger::Other`].
///
/// # Examples
///
/// ```
/// use oxigent_protocol::CompactTrigger;
///
/// assert_eq!(serde_json::from_value::<CompactTrigger>("manual".into())?, CompactTrigger::Manual);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CompactTrigger {
    /// The context limit triggered it (`auto`).
    Auto,
    /// The application asked for it (`manual`).
    Manual,
    /// A trigger this version does not know; holds its JSON string.
    Other(String),
}

/// Scheduled retry (C001-REQ-0222).
///
/// JSON: `error_status` is omitted when `None`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{ApiRetryMessage, AssistantErrorCategory, MessageId, SessionId};
///
/// let mut retry = ApiRetryMessage::new(
///     MessageId::new_random(),
///     SessionId::new_random(),
///     1,
///     10,
///     500,
///     AssistantErrorCategory::Overloaded,
/// );
/// retry.error_status = Some(529);
/// let json = serde_json::to_value(&retry)?;
/// assert_eq!(json["error"], "overloaded");
/// assert_eq!(serde_json::from_value::<ApiRetryMessage>(json)?, retry);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ApiRetryMessage {
    /// Message ID.
    pub uuid: MessageId,
    /// Session ID.
    pub session_id: SessionId,
    /// Number of the retry, from 1.
    pub attempt: u32,
    /// Most retries allowed.
    pub max_retries: u32,
    /// Delay before the retry in milliseconds.
    pub retry_delay_ms: u64,
    /// HTTP status of the failed request, if any.
    pub error_status: Option<u16>,
    /// Category of the failure.
    pub error: AssistantErrorCategory,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl ApiRetryMessage {
    /// A retry message without an HTTP status.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{ApiRetryMessage, AssistantErrorCategory, MessageId, SessionId};
    ///
    /// let retry = ApiRetryMessage::new(
    ///     MessageId::new_random(),
    ///     SessionId::new_random(),
    ///     2,
    ///     10,
    ///     1_000,
    ///     AssistantErrorCategory::RateLimit,
    /// );
    /// assert_eq!(retry.error_status, None);
    /// ```
    #[must_use]
    pub fn new(
        uuid: MessageId,
        session_id: SessionId,
        attempt: u32,
        max_retries: u32,
        retry_delay_ms: u64,
        error: AssistantErrorCategory,
    ) -> Self {
        Self {
            uuid,
            session_id,
            attempt,
            max_retries,
            retry_delay_ms,
            error_status: None,
            error,
            extra: Map::new(),
        }
    }
}

/// Denied tool call (C001-REQ-0765).
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{MessageId, PermissionDeniedMessage, SessionId};
/// use serde_json::json;
///
/// let denied = PermissionDeniedMessage::new(
///     MessageId::new_random(),
///     SessionId::new_random(),
///     "Bash",
///     "toolu_01",
///     json!({"command": "curl example.com"}),
///     "denied by rule Bash(curl:*)",
/// );
/// let json = serde_json::to_value(&denied)?;
/// assert_eq!(json["subtype"], "permission_denied");
/// assert_eq!(serde_json::from_value::<PermissionDeniedMessage>(json)?, denied);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PermissionDeniedMessage {
    /// Message ID.
    pub uuid: MessageId,
    /// Session ID.
    pub session_id: SessionId,
    /// Name of the denied tool.
    pub tool_name: String,
    /// ID of the denied call.
    pub tool_use_id: String,
    /// Input of the denied call.
    pub tool_input: Value,
    /// Why the call was denied.
    pub reason: String,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl PermissionDeniedMessage {
    /// A permission-denied message.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{MessageId, PermissionDeniedMessage, SessionId};
    ///
    /// let denied = PermissionDeniedMessage::new(
    ///     MessageId::new_random(),
    ///     SessionId::new_random(),
    ///     "Write",
    ///     "toolu_02",
    ///     serde_json::json!({}),
    ///     "user said no",
    /// );
    /// assert_eq!(denied.tool_name, "Write");
    /// ```
    #[must_use]
    pub fn new(
        uuid: MessageId,
        session_id: SessionId,
        tool_name: impl Into<String>,
        tool_use_id: impl Into<String>,
        tool_input: Value,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            uuid,
            session_id,
            tool_name: tool_name.into(),
            tool_use_id: tool_use_id.into(),
            tool_input,
            reason: reason.into(),
            extra: Map::new(),
        }
    }
}

/// Informational notice, e.g. tag "settings_not_in_effect" with the withheld keys (C001-REQ-0833).
///
/// JSON: `tag` is omitted when `None`, `keys` when empty.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{InfoLevel, InformationalMessage, MessageId, SessionId};
///
/// let mut notice = InformationalMessage::new(
///     MessageId::new_random(),
///     SessionId::new_random(),
///     InfoLevel::Warning,
///     "Some settings are not in effect",
/// );
/// notice.tag = Some("settings_not_in_effect".to_owned());
/// notice.keys = vec!["hooks".to_owned()];
/// let json = serde_json::to_value(&notice)?;
/// assert_eq!(json["level"], "warning");
/// assert_eq!(serde_json::from_value::<InformationalMessage>(json)?, notice);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct InformationalMessage {
    /// Message ID.
    pub uuid: MessageId,
    /// Session ID.
    pub session_id: SessionId,
    /// Level of the notice.
    pub level: InfoLevel,
    /// Text of the notice.
    pub content: String,
    /// Stable tag of the notice kind, if any.
    pub tag: Option<String>,
    /// Keys the notice is about, e.g. withheld settings keys.
    pub keys: Vec<String>,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl InformationalMessage {
    /// A notice without a tag or keys.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{InfoLevel, InformationalMessage, MessageId, SessionId};
    ///
    /// let notice = InformationalMessage::new(
    ///     MessageId::new_random(),
    ///     SessionId::new_random(),
    ///     InfoLevel::Info,
    ///     "hello",
    /// );
    /// assert_eq!(notice.tag, None);
    /// assert!(notice.keys.is_empty());
    /// ```
    #[must_use]
    pub fn new(
        uuid: MessageId,
        session_id: SessionId,
        level: InfoLevel,
        content: impl Into<String>,
    ) -> Self {
        Self {
            uuid,
            session_id,
            level,
            content: content.into(),
            tag: None,
            keys: Vec::new(),
            extra: Map::new(),
        }
    }
}

/// Level of an informational notice.
///
/// JSON: `"info"`, `"warning"`; any other string reads as [`InfoLevel::Other`].
///
/// # Examples
///
/// ```
/// use oxigent_protocol::InfoLevel;
///
/// assert_eq!(serde_json::to_value(InfoLevel::Info)?, "info");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InfoLevel {
    /// Information (`info`).
    Info,
    /// A warning (`warning`).
    Warning,
    /// A level this version does not know; holds its JSON string.
    Other(String),
}

/// C001-REQ-0203 order; JSON values in C001-IF-003.
///
/// JSON: `"option:bearer_token"`, `"option:api_key"`, `"option:key_helper"`,
/// `"env:ANTHROPIC_AUTH_TOKEN"`, `"env:ANTHROPIC_API_KEY"`, `"settings:apiKeyHelper"`; any other
/// string reads as [`CredentialSource::Other`].
///
/// # Examples
///
/// ```
/// use oxigent_protocol::CredentialSource;
///
/// assert_eq!(serde_json::to_value(CredentialSource::EnvApiKey)?, "env:ANTHROPIC_API_KEY");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CredentialSource {
    /// The bearer-token option (`option:bearer_token`).
    BearerTokenOption,
    /// The API-key option (`option:api_key`).
    ApiKeyOption,
    /// The key-helper option (`option:key_helper`).
    KeyHelperOption,
    /// The `ANTHROPIC_AUTH_TOKEN` environment variable (`env:ANTHROPIC_AUTH_TOKEN`).
    EnvAuthToken,
    /// The `ANTHROPIC_API_KEY` environment variable (`env:ANTHROPIC_API_KEY`).
    EnvApiKey,
    /// The `apiKeyHelper` settings entry (`settings:apiKeyHelper`).
    SettingsApiKeyHelper,
    /// A source this version does not know; holds its JSON string.
    Other(String),
}

open_string_enum!(Status, "status" { Compacting => "compacting" });
open_string_enum!(CompactTrigger, "compact trigger" { Auto => "auto", Manual => "manual" });
open_string_enum!(InfoLevel, "info level" { Info => "info", Warning => "warning" });
open_string_enum!(CredentialSource, "credential source" {
    BearerTokenOption => "option:bearer_token",
    ApiKeyOption => "option:api_key",
    KeyHelperOption => "option:key_helper",
    EnvAuthToken => "env:ANTHROPIC_AUTH_TOKEN",
    EnvApiKey => "env:ANTHROPIC_API_KEY",
    SettingsApiKeyHelper => "settings:apiKeyHelper",
});

impl SystemMessage {
    /// Session ID of the message; for an unknown subtype, the raw `session_id` when it parses.
    pub(crate) fn session_id(&self) -> Option<SessionId> {
        match self {
            Self::Init(m) => Some(m.session_id),
            Self::Status(m) => Some(m.session_id),
            Self::CompactBoundary(m) => Some(m.session_id),
            Self::ApiRetry(m) => Some(m.session_id),
            Self::PermissionDenied(m) => Some(m.session_id),
            Self::Informational(m) => Some(m.session_id),
            Self::Unknown(m) => m.raw_session_id(),
            #[cfg(oxigent_semver_probe)]
            Self::SemverProbe => None,
        }
    }

    /// Message ID; for an unknown subtype, the raw `uuid` when it parses.
    pub(crate) fn uuid(&self) -> Option<MessageId> {
        match self {
            Self::Init(m) => Some(m.uuid),
            Self::Status(m) => Some(m.uuid),
            Self::CompactBoundary(m) => Some(m.uuid),
            Self::ApiRetry(m) => Some(m.uuid),
            Self::PermissionDenied(m) => Some(m.uuid),
            Self::Informational(m) => Some(m.uuid),
            Self::Unknown(m) => m.raw_uuid(),
            #[cfg(oxigent_semver_probe)]
            Self::SemverProbe => None,
        }
    }
}

impl ToJson for SystemMessage {
    fn to_json_value(&self) -> Value {
        match self {
            Self::Init(m) => m.to_json_value(),
            Self::Status(m) => m.to_json_value(),
            Self::CompactBoundary(m) => m.to_json_value(),
            Self::ApiRetry(m) => m.to_json_value(),
            Self::PermissionDenied(m) => m.to_json_value(),
            Self::Informational(m) => m.to_json_value(),
            Self::Unknown(m) => m.raw.clone(),
            #[cfg(oxigent_semver_probe)]
            Self::SemverProbe => {
                serde_json::json!({"type": "system", "subtype": "oxigent_semver_probe"})
            }
        }
    }
}

impl FromJson for SystemMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let subtype = match value.get("subtype") {
            Some(Value::String(_)) => str_field(&value, "subtype").unwrap_or_default(),
            Some(other) => {
                return Err(ProtocolError::new(format!(
                    "system message: field `subtype`: expected a string, found {}",
                    crate::json::kind(other)
                )));
            }
            None => {
                return Err(ProtocolError::new(
                    "system message: field `subtype`: missing".to_owned(),
                ));
            }
        };
        match subtype {
            "init" => InitMessage::from_json_value(value).map(Self::Init),
            "status" => StatusMessage::from_json_value(value).map(Self::Status),
            "compact_boundary" => {
                CompactBoundaryMessage::from_json_value(value).map(Self::CompactBoundary)
            }
            "api_retry" => ApiRetryMessage::from_json_value(value).map(Self::ApiRetry),
            "permission_denied" => {
                PermissionDeniedMessage::from_json_value(value).map(Self::PermissionDenied)
            }
            "informational" => {
                InformationalMessage::from_json_value(value).map(Self::Informational)
            }
            _ => Ok(Self::Unknown(UnknownMessage::new(value))),
        }
    }
}

/// Starts reading a system message of `subtype`.
fn system_reader(
    value: Value,
    subtype: &str,
    context: &'static str,
) -> Result<Reader, ProtocolError> {
    let mut r = Reader::new(value, context)?;
    r.tag("type", "system")?;
    r.tag("subtype", subtype)?;
    Ok(r)
}

/// Starts writing a system message of `subtype`.
fn system_writer(subtype: &str, uuid: &MessageId, session_id: &SessionId) -> Writer {
    Writer::new()
        .tag("type", "system")
        .tag("subtype", subtype)
        .put("uuid", uuid)
        .put("session_id", session_id)
}

impl ToJson for InitMessage {
    fn to_json_value(&self) -> Value {
        system_writer("init", &self.uuid, &self.session_id)
            .put("cwd", &self.cwd)
            .put("model", &self.model)
            .put("permission_mode", &self.permission_mode)
            .put("tools", &self.tools)
            .put("credential_source", &self.credential_source)
            .put("oxigent_version", &self.oxigent_version)
            .finish(&self.extra)
    }
}

impl FromJson for InitMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = system_reader(value, "init", "init message")?;
        Ok(Self {
            uuid: r.req("uuid")?,
            session_id: r.req("session_id")?,
            cwd: r.req("cwd")?,
            model: r.req("model")?,
            permission_mode: r.req("permission_mode")?,
            tools: r.or_default("tools")?,
            credential_source: r.req("credential_source")?,
            oxigent_version: r.req("oxigent_version")?,
            extra: r.rest(),
        })
    }
}

impl ToJson for StatusMessage {
    fn to_json_value(&self) -> Value {
        system_writer("status", &self.uuid, &self.session_id)
            .put("status", &Nullable(&self.status))
            .opt("permission_mode", &self.permission_mode)
            .finish(&self.extra)
    }
}

impl FromJson for StatusMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = system_reader(value, "status", "status message")?;
        Ok(Self {
            uuid: r.req("uuid")?,
            session_id: r.req("session_id")?,
            status: r.opt("status")?,
            permission_mode: r.opt("permission_mode")?,
            extra: r.rest(),
        })
    }
}

impl ToJson for CompactBoundaryMessage {
    fn to_json_value(&self) -> Value {
        system_writer("compact_boundary", &self.uuid, &self.session_id)
            .put("compact_metadata", &self.compact_metadata)
            .finish(&self.extra)
    }
}

impl FromJson for CompactBoundaryMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = system_reader(value, "compact_boundary", "compact boundary message")?;
        Ok(Self {
            uuid: r.req("uuid")?,
            session_id: r.req("session_id")?,
            compact_metadata: r.req("compact_metadata")?,
            extra: r.rest(),
        })
    }
}

impl ToJson for CompactMetadata {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .put("trigger", &self.trigger)
            .put("pre_tokens", &self.pre_tokens)
            .finish(&Map::new())
    }
}

impl FromJson for CompactMetadata {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "compact metadata")?;
        Ok(Self {
            trigger: r.req("trigger")?,
            pre_tokens: r.req("pre_tokens")?,
        })
    }
}

impl ToJson for ApiRetryMessage {
    fn to_json_value(&self) -> Value {
        system_writer("api_retry", &self.uuid, &self.session_id)
            .put("attempt", &self.attempt)
            .put("max_retries", &self.max_retries)
            .put("retry_delay_ms", &self.retry_delay_ms)
            .opt("error_status", &self.error_status)
            .put("error", &self.error)
            .finish(&self.extra)
    }
}

impl FromJson for ApiRetryMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = system_reader(value, "api_retry", "API retry message")?;
        Ok(Self {
            uuid: r.req("uuid")?,
            session_id: r.req("session_id")?,
            attempt: r.req("attempt")?,
            max_retries: r.req("max_retries")?,
            retry_delay_ms: r.req("retry_delay_ms")?,
            error_status: r.opt("error_status")?,
            error: r.req("error")?,
            extra: r.rest(),
        })
    }
}

impl ToJson for PermissionDeniedMessage {
    fn to_json_value(&self) -> Value {
        system_writer("permission_denied", &self.uuid, &self.session_id)
            .put("tool_name", &self.tool_name)
            .put("tool_use_id", &self.tool_use_id)
            .put("tool_input", &self.tool_input)
            .put("reason", &self.reason)
            .finish(&self.extra)
    }
}

impl FromJson for PermissionDeniedMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = system_reader(value, "permission_denied", "permission denied message")?;
        Ok(Self {
            uuid: r.req("uuid")?,
            session_id: r.req("session_id")?,
            tool_name: r.req("tool_name")?,
            tool_use_id: r.req("tool_use_id")?,
            tool_input: r.req("tool_input")?,
            reason: r.req("reason")?,
            extra: r.rest(),
        })
    }
}

impl ToJson for InformationalMessage {
    fn to_json_value(&self) -> Value {
        system_writer("informational", &self.uuid, &self.session_id)
            .put("level", &self.level)
            .put("content", &self.content)
            .opt("tag", &self.tag)
            .non_empty("keys", &self.keys)
            .finish(&self.extra)
    }
}

impl FromJson for InformationalMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = system_reader(value, "informational", "informational message")?;
        Ok(Self {
            uuid: r.req("uuid")?,
            session_id: r.req("session_id")?,
            level: r.req("level")?,
            content: r.req("content")?,
            tag: r.opt("tag")?,
            keys: r.or_default("keys")?,
            extra: r.rest(),
        })
    }
}

serde_via_json!(
    SystemMessage,
    InitMessage,
    StatusMessage,
    CompactBoundaryMessage,
    CompactMetadata,
    ApiRetryMessage,
    PermissionDeniedMessage,
    InformationalMessage
);
