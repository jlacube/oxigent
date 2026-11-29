//! Content blocks of assistant and user messages (C001-IF-002 §3, C001-IF-003).
//!
//! A block of a `type` this version does not know deserialises to the `Unknown` variant of its
//! enum, holding the raw JSON, and serialises back unchanged (C001-REQ-0117). An `Unknown` value
//! whose raw JSON has a known `type` reads back as that known variant.

use serde_json::{Map, Value};

use crate::ProtocolError;
use crate::json::{FromJson, Reader, ToJson, Writer, open_string_enum, serde_via_json, str_field};

/// One content block of one model response (C001-REQ-0121).
///
/// JSON: an object tagged by `"type"`: `text`, `thinking`, `redacted_thinking` or `tool_use`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::ContentBlock;
/// use serde_json::json;
///
/// let block: ContentBlock = serde_json::from_value(json!({"type": "text", "text": "Hi"}))?;
/// assert_eq!(block, ContentBlock::Text { text: "Hi".to_owned() });
///
/// let future = json!({"type": "future_block", "x": 1});
/// let block: ContentBlock = serde_json::from_value(future.clone())?;
/// assert_eq!(block, ContentBlock::Unknown(future.clone()));
/// assert_eq!(serde_json::to_value(&block)?, future);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ContentBlock {
    /// Text. JSON type `text`.
    Text {
        /// The text.
        text: String,
    },
    /// Extended thinking. JSON type `thinking`.
    Thinking {
        /// The thinking text.
        thinking: String,
        /// Signature the Messages API checks when the block is sent back.
        signature: String,
    },
    /// Thinking the Messages API returned encrypted. JSON type `redacted_thinking`.
    RedactedThinking {
        /// The encrypted thinking.
        data: String,
    },
    /// A tool call. JSON type `tool_use`.
    ToolUse {
        /// Tool-use ID, referenced by the matching tool result.
        id: String,
        /// Tool name.
        name: String,
        /// Tool input, a JSON object in practice.
        input: Value,
    },
    /// A block of an unknown type: the raw JSON, kept for round trip (C001-REQ-0117).
    Unknown(Value),
}

/// One content block of a user message: text, image, tool result or unknown.
///
/// JSON: an object tagged by `"type"`: `text`, `image` or `tool_result`. An image whose source
/// type is not `base64`, and a tool result holding a content item that is neither text nor a
/// base64 image, read as `Unknown` so that their JSON survives the round trip.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{ToolResultBlock, ToolResultContent, UserContentBlock};
///
/// let result = ToolResultBlock::new(
///     "toolu_01",
///     vec![ToolResultContent::Text { text: "done".to_owned() }],
///     false,
/// );
/// let block = UserContentBlock::ToolResult(result);
/// let json = serde_json::to_value(&block)?;
/// assert_eq!(json["type"], "tool_result");
/// assert_eq!(serde_json::from_value::<UserContentBlock>(json)?, block);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum UserContentBlock {
    /// Text. JSON type `text`.
    Text {
        /// The text.
        text: String,
    },
    /// A base64 image. JSON type `image`.
    Image {
        /// The image data and media type.
        source: ImageSource,
    },
    /// The result of one tool call. JSON type `tool_result`.
    ToolResult(ToolResultBlock),
    /// A block of an unknown type or form: the raw JSON, kept for round trip (C001-REQ-0117).
    Unknown(Value),
}

/// Base64 image; media types image/png, image/jpeg, image/gif, image/webp (C001-REQ-0115).
///
/// JSON: `{"type": "base64", "media_type": …, "data": …}`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::ImageSource;
///
/// let source = ImageSource::new("image/png", "iVBORw0KGgo=");
/// let json = serde_json::to_value(&source)?;
/// assert_eq!(json["type"], "base64");
/// assert_eq!(json["media_type"], "image/png");
/// assert_eq!(serde_json::from_value::<ImageSource>(json)?, source);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ImageSource {
    /// Media type, e.g. `image/png`.
    pub media_type: String,
    /// Base64 data.
    pub data: String,
}

impl ImageSource {
    /// An image source of `media_type` holding the base64 `data`.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::ImageSource;
    ///
    /// let source = ImageSource::new("image/gif", "R0lGODlh");
    /// assert_eq!(source.media_type, "image/gif");
    /// assert_eq!(source.data, "R0lGODlh");
    /// ```
    #[must_use]
    pub fn new(media_type: impl Into<String>, data: impl Into<String>) -> Self {
        Self {
            media_type: media_type.into(),
            data: data.into(),
        }
    }
}

/// The result of one tool call, sent back to the model in a user message.
///
/// JSON: `{"type": "tool_result", "tool_use_id": …, "content": […], "is_error": …}` with the
/// optional `error_kind` (an SDK-side classification).
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{ToolErrorKind, ToolResultBlock, ToolResultContent};
///
/// let mut result = ToolResultBlock::new(
///     "toolu_01",
///     vec![ToolResultContent::Text { text: "no such file".to_owned() }],
///     true,
/// );
/// result.error_kind = Some(ToolErrorKind::NotFound);
/// let json = serde_json::to_value(&result)?;
/// assert_eq!(json["error_kind"], "not_found");
/// assert_eq!(serde_json::from_value::<ToolResultBlock>(json)?, result);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ToolResultBlock {
    /// ID of the tool call this result answers.
    pub tool_use_id: String,
    /// Result content.
    pub content: Vec<ToolResultContent>,
    /// True when the call failed.
    pub is_error: bool,
    /// SDK-side classification; never sent to the Messages API (C001-REQ-0523).
    pub error_kind: Option<ToolErrorKind>,
}

impl ToolResultBlock {
    /// A tool result answering `tool_use_id`, without an error kind.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::ToolResultBlock;
    ///
    /// let result = ToolResultBlock::new("toolu_01", Vec::new(), false);
    /// assert_eq!(result.tool_use_id, "toolu_01");
    /// assert!(result.content.is_empty());
    /// assert_eq!(result.error_kind, None);
    /// ```
    #[must_use]
    pub fn new(
        tool_use_id: impl Into<String>,
        content: Vec<ToolResultContent>,
        is_error: bool,
    ) -> Self {
        Self {
            tool_use_id: tool_use_id.into(),
            content,
            is_error,
            error_kind: None,
        }
    }
}

/// One content item of a tool result: text or a base64 image.
///
/// JSON: an object tagged by `"type"`: `text` or `image`.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{ImageSource, ToolResultContent};
///
/// let item = ToolResultContent::Image { source: ImageSource::new("image/webp", "UklGRg==") };
/// let json = serde_json::to_value(&item)?;
/// assert_eq!(json["source"]["media_type"], "image/webp");
/// assert_eq!(serde_json::from_value::<ToolResultContent>(json)?, item);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ToolResultContent {
    /// Text. JSON type `text`.
    Text {
        /// The text.
        text: String,
    },
    /// A base64 image. JSON type `image`.
    Image {
        /// The image data and media type.
        source: ImageSource,
    },
}

/// Classification of an error tool result; codes ERR-TOOL-nnn in errors.md.
///
/// JSON: the snake-case name of the variant, e.g. `"shell_not_found"`; any other string reads as
/// [`ToolErrorKind::Other`].
///
/// # Examples
///
/// ```
/// use oxigent_protocol::ToolErrorKind;
///
/// assert_eq!(serde_json::to_value(ToolErrorKind::TooLarge)?, "too_large");
/// let kind: ToolErrorKind = serde_json::from_value("future_kind".into())?;
/// assert_eq!(kind, ToolErrorKind::Other("future_kind".to_owned()));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ToolErrorKind {
    /// No shell to run the command (`shell_not_found`).
    ShellNotFound,
    /// The input does not match the tool's schema (`invalid_input`).
    InvalidInput,
    /// The tool is not available (`unavailable`).
    Unavailable,
    /// The permission check denied the call (`permission_denied`).
    PermissionDenied,
    /// The call was interrupted (`interrupted`).
    Interrupted,
    /// The call timed out (`timeout`).
    Timeout,
    /// The tool handler returned an error (`handler_failed`).
    HandlerFailed,
    /// The tool handler panicked (`handler_panicked`).
    HandlerPanicked,
    /// The file or resource does not exist (`not_found`).
    NotFound,
    /// The path is a directory (`is_directory`).
    IsDirectory,
    /// The file is binary (`binary_file`).
    BinaryFile,
    /// The file or output is too large (`too_large`).
    TooLarge,
    /// The text encoding is not supported (`encoding_unsupported`).
    EncodingUnsupported,
    /// The search text was not found (`no_match`).
    NoMatch,
    /// The search text matches more than once (`ambiguous_match`).
    AmbiguousMatch,
    /// The edit changes nothing (`no_change`).
    NoChange,
    /// The file must be read before it is edited (`read_required`).
    ReadRequired,
    /// The pattern is invalid (`invalid_pattern`).
    InvalidPattern,
    /// The command exited with a failure (`command_failed`).
    CommandFailed,
    /// A network request failed (`network_failure`).
    NetworkFailure,
    /// An HTTP request returned an error status (`http_status`).
    HttpStatus,
    /// The media type is not supported (`unsupported_media_type`).
    UnsupportedMediaType,
    /// The URL was rejected (`url_rejected`).
    UrlRejected,
    /// A limit was reached (`limit_reached`).
    LimitReached,
    /// The server tool is unavailable (`server_tool_unavailable`).
    ServerToolUnavailable,
    /// A kind this version does not know; holds its JSON string.
    Other(String),
}

open_string_enum!(ToolErrorKind, "tool error kind" {
    ShellNotFound => "shell_not_found",
    InvalidInput => "invalid_input",
    Unavailable => "unavailable",
    PermissionDenied => "permission_denied",
    Interrupted => "interrupted",
    Timeout => "timeout",
    HandlerFailed => "handler_failed",
    HandlerPanicked => "handler_panicked",
    NotFound => "not_found",
    IsDirectory => "is_directory",
    BinaryFile => "binary_file",
    TooLarge => "too_large",
    EncodingUnsupported => "encoding_unsupported",
    NoMatch => "no_match",
    AmbiguousMatch => "ambiguous_match",
    NoChange => "no_change",
    ReadRequired => "read_required",
    InvalidPattern => "invalid_pattern",
    CommandFailed => "command_failed",
    NetworkFailure => "network_failure",
    HttpStatus => "http_status",
    UnsupportedMediaType => "unsupported_media_type",
    UrlRejected => "url_rejected",
    LimitReached => "limit_reached",
    ServerToolUnavailable => "server_tool_unavailable",
});

/// The `"type"` of a block, which must be a string.
fn block_type(value: &Value, context: &str) -> Result<String, ProtocolError> {
    match value {
        Value::Object(object) => match object.get("type") {
            Some(Value::String(text)) => Ok(text.clone()),
            Some(other) => Err(ProtocolError::new(format!(
                "{context}: field `type`: expected a string, found {}",
                crate::json::kind(other)
            ))),
            None => Err(ProtocolError::new(format!(
                "{context}: field `type`: missing"
            ))),
        },
        other => Err(ProtocolError::new(format!(
            "{context}: expected an object, found {}",
            crate::json::kind(other)
        ))),
    }
}

/// True when the image block `value` has a source of a type other than `base64`.
fn has_foreign_image_source(value: &Value) -> bool {
    value
        .get("source")
        .and_then(|source| str_field(source, "type"))
        .is_some_and(|kind| kind != "base64")
}

/// True when the tool result `value` holds a content item this version cannot represent.
fn has_foreign_result_content(value: &Value) -> bool {
    value
        .get("content")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items.iter().any(|item| match str_field(item, "type") {
                Some("text") => false,
                Some("image") => has_foreign_image_source(item),
                Some(_) => true,
                None => false,
            })
        })
}

impl ToJson for ContentBlock {
    fn to_json_value(&self) -> Value {
        let none = Map::new();
        match self {
            Self::Text { text } => Writer::new().tag("type", "text").put("text", text),
            Self::Thinking {
                thinking,
                signature,
            } => Writer::new()
                .tag("type", "thinking")
                .put("thinking", thinking)
                .put("signature", signature),
            Self::RedactedThinking { data } => Writer::new()
                .tag("type", "redacted_thinking")
                .put("data", data),
            Self::ToolUse { id, name, input } => Writer::new()
                .tag("type", "tool_use")
                .put("id", id)
                .put("name", name)
                .put("input", input),
            Self::Unknown(raw) => return raw.clone(),
        }
        .finish(&none)
    }
}

impl FromJson for ContentBlock {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        const CONTEXT: &str = "content block";
        let kind = block_type(&value, CONTEXT)?;
        match kind.as_str() {
            "text" => {
                let mut r = Reader::new(value, "text block")?;
                Ok(Self::Text {
                    text: r.req("text")?,
                })
            }
            "thinking" => {
                let mut r = Reader::new(value, "thinking block")?;
                Ok(Self::Thinking {
                    thinking: r.req("thinking")?,
                    signature: r.req("signature")?,
                })
            }
            "redacted_thinking" => {
                let mut r = Reader::new(value, "redacted thinking block")?;
                Ok(Self::RedactedThinking {
                    data: r.req("data")?,
                })
            }
            "tool_use" => {
                let mut r = Reader::new(value, "tool use block")?;
                Ok(Self::ToolUse {
                    id: r.req("id")?,
                    name: r.req("name")?,
                    input: r.req("input")?,
                })
            }
            _ => Ok(Self::Unknown(value)),
        }
    }
}

impl ToJson for UserContentBlock {
    fn to_json_value(&self) -> Value {
        match self {
            Self::Text { text } => Writer::new()
                .tag("type", "text")
                .put("text", text)
                .finish(&Map::new()),
            Self::Image { source } => Writer::new()
                .tag("type", "image")
                .put("source", source)
                .finish(&Map::new()),
            Self::ToolResult(result) => result.to_json_value(),
            Self::Unknown(raw) => raw.clone(),
        }
    }
}

impl FromJson for UserContentBlock {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let kind = block_type(&value, "user content block")?;
        match kind.as_str() {
            "text" => {
                let mut r = Reader::new(value, "text block")?;
                Ok(Self::Text {
                    text: r.req("text")?,
                })
            }
            "image" if has_foreign_image_source(&value) => Ok(Self::Unknown(value)),
            "image" => {
                let mut r = Reader::new(value, "image block")?;
                Ok(Self::Image {
                    source: r.req("source")?,
                })
            }
            "tool_result" if has_foreign_result_content(&value) => Ok(Self::Unknown(value)),
            "tool_result" => ToolResultBlock::from_json_value(value).map(Self::ToolResult),
            _ => Ok(Self::Unknown(value)),
        }
    }
}

impl ToJson for ImageSource {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .tag("type", "base64")
            .put("media_type", &self.media_type)
            .put("data", &self.data)
            .finish(&Map::new())
    }
}

impl FromJson for ImageSource {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "image source")?;
        r.tag("type", "base64")?;
        Ok(Self {
            media_type: r.req("media_type")?,
            data: r.req("data")?,
        })
    }
}

impl ToJson for ToolResultBlock {
    fn to_json_value(&self) -> Value {
        Writer::new()
            .tag("type", "tool_result")
            .put("tool_use_id", &self.tool_use_id)
            .put("content", &self.content)
            .put("is_error", &self.is_error)
            .opt("error_kind", &self.error_kind)
            .finish(&Map::new())
    }
}

impl FromJson for ToolResultBlock {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let mut r = Reader::new(value, "tool result block")?;
        r.tag("type", "tool_result")?;
        Ok(Self {
            tool_use_id: r.req("tool_use_id")?,
            content: r.req("content")?,
            is_error: r.or_default("is_error")?,
            error_kind: r.opt("error_kind")?,
        })
    }
}

impl ToJson for ToolResultContent {
    fn to_json_value(&self) -> Value {
        match self {
            Self::Text { text } => Writer::new().tag("type", "text").put("text", text),
            Self::Image { source } => Writer::new().tag("type", "image").put("source", source),
        }
        .finish(&Map::new())
    }
}

impl FromJson for ToolResultContent {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        let kind = block_type(&value, "tool result content")?;
        match kind.as_str() {
            "text" => {
                let mut r = Reader::new(value, "text block")?;
                Ok(Self::Text {
                    text: r.req("text")?,
                })
            }
            "image" => {
                let mut r = Reader::new(value, "image block")?;
                Ok(Self::Image {
                    source: r.req("source")?,
                })
            }
            other => Err(ProtocolError::new(format!(
                "tool result content: unsupported type {other:?}"
            ))),
        }
    }
}

serde_via_json!(
    ContentBlock,
    UserContentBlock,
    ImageSource,
    ToolResultBlock,
    ToolResultContent
);

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read<T: FromJson>(value: Value) -> Result<T, ProtocolError> {
        T::from_json_value(value)
    }

    #[test]
    fn every_assistant_block_round_trips() {
        for block in [
            ContentBlock::Text {
                text: String::new(),
            },
            ContentBlock::Thinking {
                thinking: "hmm".into(),
                signature: "sig".into(),
            },
            ContentBlock::RedactedThinking { data: "xyz".into() },
            ContentBlock::ToolUse {
                id: "toolu_1".into(),
                name: "echo".into(),
                input: json!({"text": "Grüße"}),
            },
            ContentBlock::Unknown(json!({"type": "server_tool_use", "id": 1})),
        ] {
            assert_eq!(read::<ContentBlock>(block.to_json_value()), Ok(block));
        }
    }

    #[test]
    fn foreign_forms_read_as_unknown_user_blocks() {
        for raw in [
            json!({"type": "image", "source": {"type": "url", "url": "https://x"}}),
            json!({"type": "tool_result", "tool_use_id": "t", "is_error": false,
                   "content": [{"type": "document", "source": {}}]}),
            json!({"type": "search_result"}),
        ] {
            let block = read::<UserContentBlock>(raw.clone()).expect("reads");
            assert_eq!(block, UserContentBlock::Unknown(raw.clone()));
            assert_eq!(block.to_json_value(), raw);
        }
    }

    #[test]
    fn wrong_shapes_are_errors() {
        assert!(read::<ContentBlock>(json!({"type": "text", "text": 1})).is_err());
        assert!(read::<ContentBlock>(json!({"type": "tool_use", "id": "a"})).is_err());
        assert!(read::<ContentBlock>(json!({"text": "no type"})).is_err());
        assert!(read::<ContentBlock>(json!("text")).is_err());
        assert!(read::<UserContentBlock>(json!({"type": "tool_result", "content": []})).is_err());
        assert!(
            read::<ImageSource>(json!({"type": "url", "media_type": "a", "data": "b"})).is_err()
        );
        assert!(read::<ToolResultContent>(json!({"type": "document"})).is_err());
    }

    #[test]
    fn unknown_fields_of_blocks_are_ignored() {
        let block = read::<ContentBlock>(json!({"type": "text", "text": "a", "citations": []}))
            .expect("reads");
        assert_eq!(block, ContentBlock::Text { text: "a".into() });
    }

    #[test]
    fn error_kind_strings() {
        assert_eq!(
            ToolErrorKind::ServerToolUnavailable.to_json_value(),
            json!("server_tool_unavailable")
        );
        assert_eq!(
            read::<ToolErrorKind>(json!("shell_not_found")),
            Ok(ToolErrorKind::ShellNotFound)
        );
        assert!(read::<ToolErrorKind>(json!(1)).is_err());
    }
}
