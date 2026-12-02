//! Messages of a session's stream (C001-IF-002 §3, C001-IF-003).
//!
//! JSON: one object per message, tagged by `"type"`: `assistant`, `user`, `system` (with the tag
//! `"subtype"`), `stream_event` or `result`. Deserialisation is hand-written in two steps, `type`
//! then `subtype`, so that an unknown type or subtype keeps its raw JSON (C001-REQ-0117); unknown
//! fields of a known message are kept and written back unchanged (C001-REQ-0118).

use std::fmt;

use serde_json::{Map, Value};

use crate::json::{FromJson, Nullable, Reader, ToJson, Writer, serde_via_json, str_field};
use crate::{
    AssistantErrorCategory, ContentBlock, MessageId, ResultMessage, SessionId, StopReason,
    SystemMessage, Usage, UserContentBlock,
};

/// One message of a session's stream (C001-REQ-0116). JSON tag: "type".
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{ContentBlock, Message};
/// use serde_json::json;
///
/// let message = Message::from_json(json!({
///     "type": "assistant",
///     "uuid": "0f8fad5b-d9cb-469f-a165-70867728950e",
///     "session_id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
///     "message": {
///         "id": "msg_01",
///         "model": "claude-sonnet-4-5",
///         "role": "assistant",
///         "content": [{"type": "text", "text": "Hello"}]
///     },
///     "parent_tool_use_id": null
/// }))?;
/// match &message {
///     Message::Assistant(assistant) => {
///         assert_eq!(assistant.message.content, vec![ContentBlock::Text { text: "Hello".into() }]);
///     }
///     Message::User(_) | Message::System(_) | Message::StreamEvent(_) | Message::Result(_) => {}
///     Message::Unknown(_) => {}
///     _ => {} // the enum is non-exhaustive: later versions may add variants
/// }
/// # Ok::<(), oxigent_protocol::ProtocolError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Message {
    /// One content block of one model response. JSON type `assistant`.
    Assistant(AssistantMessage),
    /// Tool results and synthetic user content. JSON type `user`.
    User(UserMessage),
    /// A system message. JSON type `system`.
    System(SystemMessage),
    /// A raw Messages API stream event. JSON type `stream_event`.
    StreamEvent(StreamEventMessage),
    /// The end of a turn. JSON type `result`.
    Result(ResultMessage),
    /// Unknown "type": raw JSON kept for round trip (C001-REQ-0117).
    Unknown(UnknownMessage),
    /// Semver probe of the downstream-compatibility suite C001-TC-001; never in a normal build.
    #[cfg(oxigent_semver_probe)]
    #[doc(hidden)]
    SemverProbe,
}

impl Message {
    /// Session ID of the message.
    ///
    /// `None` only for an unknown message whose raw `session_id` is absent or not a UUID.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{Message, UnknownMessage};
    /// use serde_json::json;
    ///
    /// let unknown = Message::Unknown(UnknownMessage::new(json!({"type": "future_type"})));
    /// assert_eq!(unknown.session_id(), None);
    ///
    /// let unknown = Message::Unknown(UnknownMessage::new(json!({
    ///     "type": "future_type",
    ///     "session_id": "7c9e6679-7425-40de-944b-e07fc1f90ae7"
    /// })));
    /// assert_eq!(unknown.session_id().map(|id| id.to_string()).as_deref(),
    ///            Some("7c9e6679-7425-40de-944b-e07fc1f90ae7"));
    /// ```
    #[must_use]
    pub fn session_id(&self) -> Option<SessionId> {
        match self {
            Self::Assistant(m) => Some(m.session_id),
            Self::User(m) => Some(m.session_id),
            Self::System(m) => m.session_id(),
            Self::StreamEvent(m) => Some(m.session_id),
            Self::Result(m) => Some(m.session_id),
            Self::Unknown(m) => m.raw_session_id(),
            #[cfg(oxigent_semver_probe)]
            Self::SemverProbe => None,
        }
    }

    /// Message ID of the message (C001-REQ-0120).
    ///
    /// `None` only for an unknown message whose raw `uuid` is absent or not a UUID.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{ApiUserMessage, Message, MessageId, SessionId, UserContentBlock, UserMessage};
    ///
    /// let uuid = MessageId::new_random();
    /// let content = vec![UserContentBlock::Text { text: "Hi".into() }];
    /// let user = UserMessage::new(uuid, SessionId::new_random(), ApiUserMessage::new(content));
    /// assert_eq!(Message::User(user).uuid(), Some(uuid));
    /// ```
    #[must_use]
    pub fn uuid(&self) -> Option<MessageId> {
        match self {
            Self::Assistant(m) => Some(m.uuid),
            Self::User(m) => Some(m.uuid),
            Self::System(m) => m.uuid(),
            Self::StreamEvent(m) => Some(m.uuid),
            Self::Result(m) => Some(m.uuid),
            Self::Unknown(m) => m.raw_uuid(),
            #[cfg(oxigent_semver_probe)]
            Self::SemverProbe => None,
        }
    }

    /// The JSON form of the message (C001-IF-003).
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{Message, MessageId, SessionId, StreamEventMessage};
    /// use serde_json::json;
    ///
    /// let event = StreamEventMessage::new(
    ///     MessageId::new_random(),
    ///     SessionId::new_random(),
    ///     json!({"type": "message_stop"}),
    /// );
    /// let json = Message::StreamEvent(event).to_json();
    /// assert_eq!(json["type"], "stream_event");
    /// assert_eq!(json["event"]["type"], "message_stop");
    /// assert!(json["parent_tool_use_id"].is_null());
    /// ```
    #[must_use]
    pub fn to_json(&self) -> Value {
        self.to_json_value()
    }

    /// Reads a message from its JSON form (C001-IF-003).
    ///
    /// Errors only when the JSON is not an object, has no string "type",
    /// or a known type has a known field of the wrong shape.
    ///
    /// An unknown `type` gives [`Message::Unknown`]; an unknown system `subtype` gives
    /// [`SystemMessage::Unknown`]; both hold the JSON unchanged. A required field that is absent
    /// counts as a field of the wrong shape.
    ///
    /// # Errors
    ///
    /// A [`ProtocolError`] naming the message kind and the field at fault.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::Message;
    /// use serde_json::json;
    ///
    /// let fixture = json!({"type": "future_type", "uuid": "u1", "session_id": "s1", "x": 1});
    /// let Message::Unknown(unknown) = Message::from_json(fixture.clone())? else { panic!() };
    /// assert_eq!(unknown.raw, fixture);
    ///
    /// assert!(Message::from_json(json!([1, 2])).is_err());
    /// assert!(Message::from_json(json!({"type": 7})).is_err());
    /// assert!(Message::from_json(json!({"type": "assistant", "uuid": "u1"})).is_err());
    /// # Ok::<(), oxigent_protocol::ProtocolError>(())
    /// ```
    pub fn from_json(value: Value) -> Result<Message, ProtocolError> {
        Self::from_json_value(value)
    }
}

/// A message of an unknown `type` or system `subtype`: the raw JSON, kept for round trip
/// (C001-REQ-0117).
///
/// The raw JSON is written back unchanged. A raw value whose `type` (and `subtype`) is known
/// reads back as that known message, not as an unknown one.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{Message, UnknownMessage};
/// use serde_json::json;
///
/// let raw = json!({"type": "future_type", "n": 1});
/// let message = Message::Unknown(UnknownMessage::new(raw.clone()));
/// assert_eq!(message.to_json(), raw);
/// assert_eq!(serde_json::from_str::<Message>(&serde_json::to_string(&message)?)?, message);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UnknownMessage {
    /// The message JSON as received.
    pub raw: Value,
}

impl UnknownMessage {
    /// An unknown message holding `raw`.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::UnknownMessage;
    ///
    /// let unknown = UnknownMessage::new(serde_json::json!({"type": "future_type"}));
    /// assert_eq!(unknown.raw["type"], "future_type");
    /// ```
    #[must_use]
    pub fn new(raw: Value) -> Self {
        Self { raw }
    }

    pub(crate) fn raw_session_id(&self) -> Option<SessionId> {
        str_field(&self.raw, "session_id").and_then(|text| text.parse().ok())
    }

    pub(crate) fn raw_uuid(&self) -> Option<MessageId> {
        str_field(&self.raw, "uuid").and_then(|text| text.parse().ok())
    }
}

/// JSON that cannot be read as a protocol value.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::Message;
///
/// let error = Message::from_json(serde_json::json!("not an object")).unwrap_err();
/// assert!(error.reason.contains("object"), "{error}");
/// assert_eq!(error.to_string(), error.reason);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ProtocolError {
    /// What is wrong, naming the message kind and field.
    pub reason: String,
}

impl ProtocolError {
    pub(crate) fn new(reason: String) -> Self {
        Self { reason }
    }
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.reason)
    }
}

impl std::error::Error for ProtocolError {}

/// One content block of one model response (C001-REQ-0121).
///
/// JSON: `{"type": "assistant", "uuid", "session_id", "message": {…}, "parent_tool_use_id"}` with
/// the optional `error`. `parent_tool_use_id` is always written (`null` when `None`).
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{ApiAssistantMessage, AssistantMessage, ContentBlock, Message, MessageId, SessionId};
///
/// let api = ApiAssistantMessage::new(
///     "msg_01",
///     "claude-sonnet-4-5",
///     vec![ContentBlock::Text { text: "Grüße 👋".into() }],
/// );
/// let assistant = AssistantMessage::new(MessageId::new_random(), SessionId::new_random(), api);
/// let message = Message::Assistant(assistant);
/// let text = serde_json::to_string(&message)?;
/// assert_eq!(serde_json::from_str::<Message>(&text)?, message);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AssistantMessage {
    /// Message ID.
    pub uuid: MessageId,
    /// Session ID.
    pub session_id: SessionId,
    /// The Messages API response, holding one content block.
    pub message: ApiAssistantMessage,
    /// Always None in CHG-001 (no subagents).
    pub parent_tool_use_id: Option<String>,
    /// Set on the message that reports a failed request (C001-REQ-0224).
    pub error: Option<AssistantErrorCategory>,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl AssistantMessage {
    /// An assistant message without a parent tool call or error.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{ApiAssistantMessage, AssistantErrorCategory, AssistantMessage, MessageId, SessionId};
    ///
    /// let api = ApiAssistantMessage::new("msg_02", "claude-sonnet-4-5", Vec::new());
    /// let mut failed = AssistantMessage::new(MessageId::new_random(), SessionId::new_random(), api);
    /// failed.error = Some(AssistantErrorCategory::Overloaded);
    /// assert_eq!(failed.parent_tool_use_id, None);
    /// ```
    #[must_use]
    pub fn new(uuid: MessageId, session_id: SessionId, message: ApiAssistantMessage) -> Self {
        Self {
            uuid,
            session_id,
            message,
            parent_tool_use_id: None,
            error: None,
            extra: Map::new(),
        }
    }
}

/// The Messages API response an assistant message carries.
///
/// JSON: `{"id", "model", "role": "assistant", "content": […]}` with the optional `stop_reason`
/// and `usage`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{ApiAssistantMessage, ContentBlock, StopReason};
///
/// let mut api = ApiAssistantMessage::new("msg_01", "claude-sonnet-4-5", vec![ContentBlock::Text {
///     text: "Done".into(),
/// }]);
/// api.stop_reason = Some(StopReason::EndTurn);
/// let json = serde_json::to_value(&api)?;
/// assert_eq!(json["role"], "assistant");
/// assert_eq!(json["stop_reason"], "end_turn");
/// assert!(json.get("usage").is_none());
/// assert_eq!(serde_json::from_value::<ApiAssistantMessage>(json)?, api);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ApiAssistantMessage {
    /// API message ID shared by every block of one response.
    pub id: String,
    /// Model ID.
    pub model: String,
    /// Exactly one block; empty only on an error message.
    pub content: Vec<ContentBlock>,
    /// Stop reason of the response.
    pub stop_reason: Option<StopReason>,
    /// Token usage of the response.
    pub usage: Option<Usage>,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl ApiAssistantMessage {
    /// A response without a stop reason or usage.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{ApiAssistantMessage, Usage};
    ///
    /// let mut api = ApiAssistantMessage::new("msg_01", "claude-sonnet-4-5", Vec::new());
    /// api.usage = Some(Usage::default());
    /// assert_eq!(api.id, "msg_01");
    /// ```
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        model: impl Into<String>,
        content: Vec<ContentBlock>,
    ) -> Self {
        Self {
            id: id.into(),
            model: model.into(),
            content,
            stop_reason: None,
            usage: None,
            extra: Map::new(),
        }
    }
}

/// Tool results and synthetic user content produced by the runtime.
///
/// JSON: `{"type": "user", "uuid", "session_id", "message": {…}, "parent_tool_use_id",
/// "is_synthetic"}`; `is_synthetic` is always written (C001-TS-01111) and reads as `false` when
/// absent.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{ApiUserMessage, MessageId, SessionId, ToolResultBlock, UserContentBlock, UserMessage};
///
/// let result = ToolResultBlock::new("toolu_01", Vec::new(), true);
/// let mut user = UserMessage::new(
///     MessageId::new_random(),
///     SessionId::new_random(),
///     ApiUserMessage::new(vec![UserContentBlock::ToolResult(result)]),
/// );
/// // Written also when false (C001-TS-01111); an absent field reads as false.
/// let mut json = serde_json::to_value(&user)?;
/// assert_eq!(json["is_synthetic"], false);
/// json.as_object_mut().map(|o| o.remove("is_synthetic"));
/// assert_eq!(serde_json::from_value::<UserMessage>(json)?, user);
/// user.is_synthetic = true;
/// let json = serde_json::to_value(&user)?;
/// assert_eq!(json["is_synthetic"], true);
/// assert_eq!(serde_json::from_value::<UserMessage>(json)?, user);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UserMessage {
    /// Message ID.
    pub uuid: MessageId,
    /// Session ID.
    pub session_id: SessionId,
    /// The user content.
    pub message: ApiUserMessage,
    /// Tool call this message belongs to; always `None` in CHG-001.
    pub parent_tool_use_id: Option<String>,
    /// True when the runtime wrote the content (interrupted-call results, C001-REQ-0138).
    pub is_synthetic: bool,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl UserMessage {
    /// A user message, not synthetic, without a parent tool call.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{ApiUserMessage, MessageId, SessionId, UserContentBlock, UserMessage};
    ///
    /// let content = vec![UserContentBlock::Text { text: "Hi".into() }];
    /// let user = UserMessage::new(MessageId::new_random(), SessionId::new_random(), ApiUserMessage::new(content));
    /// assert!(!user.is_synthetic);
    /// ```
    #[must_use]
    pub fn new(uuid: MessageId, session_id: SessionId, message: ApiUserMessage) -> Self {
        Self {
            uuid,
            session_id,
            message,
            parent_tool_use_id: None,
            is_synthetic: false,
            extra: Map::new(),
        }
    }
}

/// The user content a user message carries.
///
/// JSON: `{"role": "user", "content": […]}`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{ApiUserMessage, UserContentBlock};
///
/// let api = ApiUserMessage::new(vec![UserContentBlock::Text { text: "Hi".into() }]);
/// let json = serde_json::to_value(&api)?;
/// assert_eq!(json["role"], "user");
/// assert_eq!(serde_json::from_value::<ApiUserMessage>(json)?, api);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ApiUserMessage {
    /// Content blocks.
    pub content: Vec<UserContentBlock>,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl ApiUserMessage {
    /// User content of `content`.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::ApiUserMessage;
    ///
    /// assert!(ApiUserMessage::new(Vec::new()).content.is_empty());
    /// ```
    #[must_use]
    pub fn new(content: Vec<UserContentBlock>) -> Self {
        Self {
            content,
            extra: Map::new(),
        }
    }
}

/// Raw Messages API stream event (C001-REQ-0123); payload kept as JSON.
///
/// JSON: `{"type": "stream_event", "uuid", "session_id", "event": {…}, "parent_tool_use_id"}`;
/// `parent_tool_use_id` is always written (`null` when `None`).
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{MessageId, SessionId, StreamEventMessage};
/// use serde_json::json;
///
/// let event = StreamEventMessage::new(
///     MessageId::new_random(),
///     SessionId::new_random(),
///     json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "H"}}),
/// );
/// let json = serde_json::to_value(&event)?;
/// assert_eq!(serde_json::from_value::<StreamEventMessage>(json)?, event);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StreamEventMessage {
    /// Message ID.
    pub uuid: MessageId,
    /// Session ID.
    pub session_id: SessionId,
    /// The raw stream event, passed through unchanged.
    pub event: Value,
    /// Tool call this event belongs to; always `None` in CHG-001.
    pub parent_tool_use_id: Option<String>,
    /// Unknown fields read from JSON, written back unchanged (C001-REQ-0118).
    extra: Map<String, Value>,
}

impl StreamEventMessage {
    /// A stream-event message without a parent tool call.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{MessageId, SessionId, StreamEventMessage};
    ///
    /// let event = StreamEventMessage::new(
    ///     MessageId::new_random(),
    ///     SessionId::new_random(),
    ///     serde_json::json!({"type": "message_start"}),
    /// );
    /// assert_eq!(event.parent_tool_use_id, None);
    /// ```
    #[must_use]
    pub fn new(uuid: MessageId, session_id: SessionId, event: Value) -> Self {
        Self {
            uuid,
            session_id,
            event,
            parent_tool_use_id: None,
            extra: Map::new(),
        }
    }

    /// Value of event["type"], e.g. "content_block_delta".
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{MessageId, SessionId, StreamEventMessage};
    /// use serde_json::json;
    ///
    /// let (uuid, session) = (MessageId::new_random(), SessionId::new_random());
    /// let event = StreamEventMessage::new(uuid, session, json!({"type": "content_block_delta"}));
    /// assert_eq!(event.event_type(), Some("content_block_delta"));
    /// let event = StreamEventMessage::new(uuid, session, json!({"no_type": true}));
    /// assert_eq!(event.event_type(), None);
    /// ```
    #[must_use]
    pub fn event_type(&self) -> Option<&str> {
        str_field(&self.event, "type")
    }
}

impl ToJson for Message {
    fn to_json_value(&self) -> Value {
        match self {
            Self::Assistant(m) => m.to_json_value(),
            Self::User(m) => m.to_json_value(),
            Self::System(m) => m.to_json_value(),
            Self::StreamEvent(m) => m.to_json_value(),
            Self::Result(m) => m.to_json_value(),
            Self::Unknown(m) => m.raw.clone(),
            #[cfg(oxigent_semver_probe)]
            Self::SemverProbe => Writer::new()
                .tag("type", "oxigent_semver_probe")
                .finish(&Map::new()),
        }
    }
}

impl FromJson for Message {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let kind = match &value {
            Value::Object(object) => match object.get("type") {
                Some(Value::String(kind)) => kind.as_str(),
                Some(other) => {
                    return Err(ProtocolError::new(format!(
                        "message: field `type`: expected a string, found {}",
                        crate::json::kind(other)
                    )));
                }
                None => {
                    return Err(ProtocolError::new(
                        "message: field `type`: missing".to_owned(),
                    ));
                }
            },
            other => {
                return Err(ProtocolError::new(format!(
                    "message: expected an object, found {}",
                    crate::json::kind(other)
                )));
            }
        };
        match kind {
            "assistant" => AssistantMessage::from_json_value(value).map(Self::Assistant),
            "user" => UserMessage::from_json_value(value).map(Self::User),
            "system" => SystemMessage::from_json_value(value).map(Self::System),
            "stream_event" => StreamEventMessage::from_json_value(value).map(Self::StreamEvent),
            "result" => ResultMessage::from_json_value(value).map(Self::Result),
            _ => Ok(Self::Unknown(UnknownMessage::new(value))),
        }
    }
}

impl ToJson for UnknownMessage {
    fn to_json_value(&self) -> Value {
        self.raw.clone()
    }
}

impl FromJson for UnknownMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        Ok(Self::new(value))
    }
}

impl ToJson for AssistantMessage {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .tag("type", "assistant")
            .put("uuid", &self.uuid)
            .put("session_id", &self.session_id)
            .put("message", &self.message)
            .put("parent_tool_use_id", &Nullable(&self.parent_tool_use_id))
            .opt("error", &self.error)
            .finish(&self.extra)
    }
}

impl FromJson for AssistantMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "assistant message")?;
        r.tag("type", "assistant")?;
        Ok(Self {
            uuid: r.req("uuid")?,
            session_id: r.req("session_id")?,
            message: r.req("message")?,
            parent_tool_use_id: r.opt("parent_tool_use_id")?,
            error: r.opt("error")?,
            extra: r.rest(),
        })
    }
}

impl ToJson for ApiAssistantMessage {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .put("id", &self.id)
            .put("model", &self.model)
            .tag("role", "assistant")
            .put("content", &self.content)
            .opt("stop_reason", &self.stop_reason)
            .opt("usage", &self.usage)
            .finish(&self.extra)
    }
}

impl FromJson for ApiAssistantMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "assistant API message")?;
        r.tag("role", "assistant")?;
        Ok(Self {
            id: r.req("id")?,
            model: r.req("model")?,
            content: r.req("content")?,
            stop_reason: r.opt("stop_reason")?,
            usage: r.opt("usage")?,
            extra: r.rest(),
        })
    }
}

impl ToJson for UserMessage {
    fn to_json_value(&self) -> Value {
        let writer = Writer::new()
            .tag("type", "user")
            .put("uuid", &self.uuid)
            .put("session_id", &self.session_id)
            .put("message", &self.message)
            .put("parent_tool_use_id", &Nullable(&self.parent_tool_use_id))
            .put("is_synthetic", &self.is_synthetic);
        writer.finish(&self.extra)
    }
}

impl FromJson for UserMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "user message")?;
        r.tag("type", "user")?;
        Ok(Self {
            uuid: r.req("uuid")?,
            session_id: r.req("session_id")?,
            message: r.req("message")?,
            parent_tool_use_id: r.opt("parent_tool_use_id")?,
            is_synthetic: r.or_default("is_synthetic")?,
            extra: r.rest(),
        })
    }
}

impl ToJson for ApiUserMessage {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .tag("role", "user")
            .put("content", &self.content)
            .finish(&self.extra)
    }
}

impl FromJson for ApiUserMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "user API message")?;
        r.tag("role", "user")?;
        Ok(Self {
            content: r.req("content")?,
            extra: r.rest(),
        })
    }
}

impl ToJson for StreamEventMessage {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .tag("type", "stream_event")
            .put("uuid", &self.uuid)
            .put("session_id", &self.session_id)
            .put("event", &self.event)
            .put("parent_tool_use_id", &Nullable(&self.parent_tool_use_id))
            .finish(&self.extra)
    }
}

impl FromJson for StreamEventMessage {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "stream event message")?;
        r.tag("type", "stream_event")?;
        Ok(Self {
            uuid: r.req("uuid")?,
            session_id: r.req("session_id")?,
            event: r.req("event")?,
            parent_tool_use_id: r.opt("parent_tool_use_id")?,
            extra: r.rest(),
        })
    }
}

serde_via_json!(
    Message,
    UnknownMessage,
    AssistantMessage,
    ApiAssistantMessage,
    UserMessage,
    ApiUserMessage,
    StreamEventMessage
);
