//! Shared `proptest` generators of the protocol messages (C001-TC-002, C001-TC-004).
//!
//! Used by `round_trip.rs` (C001-T-006) and `schema_messages.rs` (C001-T-008).

#![allow(dead_code, unused_imports)]

use std::collections::{BTreeMap, HashSet};

use oxigent_protocol::{
    ApiAssistantMessage, ApiRetryMessage, ApiUserMessage, AssistantErrorCategory, AssistantMessage,
    CompactBoundaryMessage, CompactMetadata, CompactTrigger, ContentBlock, CredentialSource,
    ImageSource, InfoLevel, InformationalMessage, InitMessage, Message, MessageId,
    PermissionDeniedMessage, PermissionMode, PermissionRule, PermissionUpdate,
    PermissionUpdateKind, ResultMessage, RuleBehavior, SessionId, Status, StatusMessage,
    StopReason, StreamEventMessage, SystemMessage, TerminalReason, ToolErrorKind, ToolResultBlock,
    ToolResultContent, UnknownMessage, UpdateDestination, Usage, UserContentBlock, UserMessage,
};
use proptest::prelude::*;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

// ---------------------------------------------------------------------------------------------
// Generators
// ---------------------------------------------------------------------------------------------

/// Text including non-ASCII characters, control characters and the empty string.
pub fn text() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        Just(String::new()),
        Just("Grüße 👋".to_owned()),
        "[a-z]{1,12}",
    ]
}

pub fn uuid_text() -> impl Strategy<Value = String> {
    any::<u128>().prop_map(|bits| {
        format!(
            "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
            bits >> 96,
            (bits >> 80) & 0xFFFF,
            (bits >> 64) & 0xFFFF,
            (bits >> 48) & 0xFFFF,
            bits & 0xFFFF_FFFF_FFFF
        )
    })
}

pub fn session_id() -> impl Strategy<Value = SessionId> {
    uuid_text().prop_map(|text| text.parse().expect("generated UUID text parses"))
}

pub fn message_id() -> impl Strategy<Value = MessageId> {
    uuid_text().prop_map(|text| text.parse().expect("generated UUID text parses"))
}

/// Arbitrary JSON, nested up to three levels, with finite numbers only (JSON has no others).
pub fn json_value() -> BoxedStrategy<Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(Value::from),
        any::<u64>().prop_map(Value::from),
        (-1.0e12_f64..1.0e12).prop_map(Value::from),
        text().prop_map(Value::String),
    ];
    leaf.prop_recursive(3, 24, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(Value::Array),
            prop::collection::btree_map(text(), inner, 0..4)
                .prop_map(|entries| Value::Object(entries.into_iter().collect())),
        ]
    })
    .boxed()
}

/// A JSON object whose keys never collide with a protocol field name.
pub fn json_object() -> BoxedStrategy<Map<String, Value>> {
    prop::collection::btree_map("f_[a-z0-9_]{0,10}", json_value(), 0..4)
        .prop_map(|entries| entries.into_iter().collect())
        .boxed()
}

/// A string that is not one of the `known` values: an `Other` value of an open enum.
pub fn unknown_string(known: &'static [&'static str]) -> impl Strategy<Value = String> {
    "x_[a-z_]{0,12}".prop_filter("collides with a known value", move |s| {
        !known.contains(&s.as_str())
    })
}

static WRITTEN_ONLY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Restricts the generators of this process to values oxigent itself writes: no `Other` value of
/// an open enum, no unknown user content block, no unknown system subtype. The schema of
/// C001-IF-003 describes these documents; the unknown values exist for reading newer peers
/// (C001-REQ-0117). Call it before building a strategy.
pub fn set_written_only() {
    WRITTEN_ONLY.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Whether [`set_written_only`] was called.
pub fn written_only() -> bool {
    WRITTEN_ONLY.load(std::sync::atomic::Ordering::SeqCst)
}

/// A value of an open string enum: one of the `known` strings or, unless [`written_only`], an
/// unknown one.
pub fn open_enum<T: DeserializeOwned + std::fmt::Debug + 'static>(
    known: &'static [&'static str],
) -> BoxedStrategy<T> {
    let text = if written_only() {
        prop::sample::select(known).prop_map(str::to_owned).boxed()
    } else {
        prop_oneof![
            prop::sample::select(known).prop_map(str::to_owned),
            unknown_string(known),
        ]
        .boxed()
    };
    text.prop_map(|text| serde_json::from_value(Value::String(text)).expect("strings always read"))
        .boxed()
}

pub const STOP_REASONS: &[&str] = &[
    "end_turn",
    "tool_use",
    "max_tokens",
    "stop_sequence",
    "pause_turn",
    "refusal",
    "model_context_window_exceeded",
];
pub const ERROR_CATEGORIES: &[&str] = &[
    "authentication_failed",
    "oauth_org_not_allowed",
    "account_on_hold",
    "billing_error",
    "rate_limit",
    "overloaded",
    "invalid_request",
    "model_not_found",
    "server_error",
    "max_output_tokens",
    "cloud_credential_error",
    "unknown",
];
pub const TOOL_ERROR_KINDS: &[&str] = &[
    "shell_not_found",
    "invalid_input",
    "unavailable",
    "permission_denied",
    "interrupted",
    "timeout",
    "handler_failed",
    "handler_panicked",
    "not_found",
    "is_directory",
    "binary_file",
    "too_large",
    "encoding_unsupported",
    "no_match",
    "ambiguous_match",
    "no_change",
    "read_required",
    "invalid_pattern",
    "command_failed",
    "network_failure",
    "http_status",
    "unsupported_media_type",
    "url_rejected",
    "limit_reached",
    "server_tool_unavailable",
];
pub const PERMISSION_MODES: &[&str] = &["default", "acceptEdits", "dontAsk", "bypassPermissions"];
pub const CREDENTIAL_SOURCES: &[&str] = &[
    "option:bearer_token",
    "option:api_key",
    "option:key_helper",
    "env:ANTHROPIC_AUTH_TOKEN",
    "env:ANTHROPIC_API_KEY",
    "settings:apiKeyHelper",
];
pub const RESULT_SUBTYPES: &[&str] = &[
    "success",
    "error_max_turns",
    "error_max_budget_usd",
    "error_during_execution",
];
pub const TERMINAL_REASONS: &[&str] = &[
    "completed",
    "max_turns",
    "budget_exhausted",
    "aborted_streaming",
    "aborted_tools",
    "api_error",
    "turn_setup_failed",
    "prompt_too_long",
    "rapid_refill_breaker",
];
pub const MEDIA_TYPES: &[&str] = &["image/png", "image/jpeg", "image/gif", "image/webp"];
pub const EVENT_TYPES: &[&str] = &[
    "message_start",
    "content_block_start",
    "content_block_delta",
    "content_block_stop",
    "message_delta",
    "message_stop",
];

pub fn usage() -> impl Strategy<Value = Usage> {
    any::<[u64; 5]>().prop_map(|counts| {
        let mut usage = Usage::default();
        usage.input_tokens = counts[0];
        usage.output_tokens = counts[1];
        usage.cache_read_input_tokens = counts[2];
        usage.cache_creation_input_tokens = counts[3];
        usage.web_search_requests = counts[4];
        usage
    })
}

pub fn usage_json() -> impl Strategy<Value = Value> {
    usage().prop_map(|usage| serde_json::to_value(usage).expect("serialises"))
}

/// An object tagged with an unknown `type`, with arbitrary other fields.
pub fn unknown_block() -> BoxedStrategy<Value> {
    (unknown_string(&[]), json_object())
        .prop_map(|(kind, mut object)| {
            object.insert("type".to_owned(), Value::String(kind));
            Value::Object(object)
        })
        .boxed()
}

pub fn content_block() -> BoxedStrategy<ContentBlock> {
    prop_oneof![
        text().prop_map(|text| ContentBlock::Text { text }),
        (text(), text()).prop_map(|(thinking, signature)| ContentBlock::Thinking {
            thinking,
            signature
        }),
        text().prop_map(|data| ContentBlock::RedactedThinking { data }),
        (text(), text(), json_object()).prop_map(|(id, name, input)| ContentBlock::ToolUse {
            id,
            name,
            input: Value::Object(input),
        }),
        unknown_block().prop_map(ContentBlock::Unknown),
    ]
    .boxed()
}

pub fn image_source() -> BoxedStrategy<ImageSource> {
    (
        prop::sample::select(MEDIA_TYPES),
        "[A-Za-z0-9+/]{0,40}={0,2}",
    )
        .prop_map(|(media_type, data)| ImageSource::new(media_type, data))
        .boxed()
}

pub fn tool_result() -> BoxedStrategy<ToolResultBlock> {
    let item = prop_oneof![
        text().prop_map(|text| ToolResultContent::Text { text }),
        image_source().prop_map(|source| ToolResultContent::Image { source }),
    ];
    (
        text(),
        prop::collection::vec(item, 0..3),
        any::<bool>(),
        proptest::option::of(open_enum::<ToolErrorKind>(TOOL_ERROR_KINDS)),
    )
        .prop_map(|(tool_use_id, content, is_error, error_kind)| {
            let mut result = ToolResultBlock::new(tool_use_id, content, is_error);
            result.error_kind = error_kind;
            result
        })
        .boxed()
}

pub fn user_content_block() -> BoxedStrategy<UserContentBlock> {
    if written_only() {
        return prop_oneof![
            text().prop_map(|text| UserContentBlock::Text { text }),
            image_source().prop_map(|source| UserContentBlock::Image { source }),
            tool_result().prop_map(UserContentBlock::ToolResult),
        ]
        .boxed();
    }
    prop_oneof![
        text().prop_map(|text| UserContentBlock::Text { text }),
        image_source().prop_map(|source| UserContentBlock::Image { source }),
        tool_result().prop_map(UserContentBlock::ToolResult),
        unknown_block().prop_map(UserContentBlock::Unknown),
    ]
    .boxed()
}

pub fn assistant() -> BoxedStrategy<Message> {
    (
        (message_id(), session_id(), text(), text()),
        prop::collection::vec(content_block(), 0..=1),
        proptest::option::of(open_enum::<StopReason>(STOP_REASONS)),
        proptest::option::of(usage()),
        proptest::option::of(text()),
        proptest::option::of(open_enum::<AssistantErrorCategory>(ERROR_CATEGORIES)),
    )
        .prop_map(
            |((uuid, session, id, model), content, stop_reason, usage, parent, error)| {
                let mut api = ApiAssistantMessage::new(id, model, content);
                api.stop_reason = stop_reason;
                api.usage = usage;
                let mut message = AssistantMessage::new(uuid, session, api);
                message.parent_tool_use_id = parent;
                message.error = error;
                Message::Assistant(message)
            },
        )
        .boxed()
}

pub fn user() -> BoxedStrategy<Message> {
    (
        message_id(),
        session_id(),
        prop::collection::vec(user_content_block(), 1..3),
        proptest::option::of(text()),
        any::<bool>(),
    )
        .prop_map(|(uuid, session, content, parent, is_synthetic)| {
            let mut message = UserMessage::new(uuid, session, ApiUserMessage::new(content));
            message.parent_tool_use_id = parent;
            message.is_synthetic = is_synthetic;
            Message::User(message)
        })
        .boxed()
}

pub fn stream_event() -> BoxedStrategy<Message> {
    (
        message_id(),
        session_id(),
        prop::sample::select(EVENT_TYPES),
        json_object(),
        proptest::option::of(text()),
    )
        .prop_map(|(uuid, session, kind, mut event, parent)| {
            event.insert("type".to_owned(), json!(kind));
            let mut message = StreamEventMessage::new(uuid, session, Value::Object(event));
            // C001-IF-003: a stream event written by this version has no parent tool call.
            message.parent_tool_use_id = if written_only() { None } else { parent };
            Message::StreamEvent(message)
        })
        .boxed()
}

pub fn system() -> BoxedStrategy<Message> {
    let ids = || (message_id(), session_id());
    let init = (
        ids(),
        (text(), text(), text()),
        open_enum::<PermissionMode>(PERMISSION_MODES),
        open_enum::<CredentialSource>(CREDENTIAL_SOURCES),
        prop::collection::vec(text(), 0..4),
    )
        .prop_map(
            |((uuid, session), (cwd, model, version), mode, source, mut tools)| {
                if written_only() {
                    // Tool names of a session are distinct (C001-IF-003 `uniqueItems`).
                    let mut seen = std::collections::HashSet::new();
                    tools.retain(|t| seen.insert(t.clone()));
                }
                let mut init = InitMessage::new(uuid, session, cwd, model, mode, source, version);
                init.tools = tools;
                SystemMessage::Init(init)
            },
        );
    let status = (
        ids(),
        proptest::option::of(open_enum::<Status>(&["compacting"])),
        proptest::option::of(open_enum::<PermissionMode>(PERMISSION_MODES)),
    )
        .prop_map(|((uuid, session), status, mode)| {
            let mut message = StatusMessage::new(uuid, session, status);
            message.permission_mode = mode;
            SystemMessage::Status(message)
        });
    let compact = (
        ids(),
        open_enum::<CompactTrigger>(&["auto", "manual"]),
        any::<u64>(),
    )
        .prop_map(|((uuid, session), trigger, pre_tokens)| {
            SystemMessage::CompactBoundary(CompactBoundaryMessage::new(
                uuid,
                session,
                CompactMetadata::new(trigger, pre_tokens),
            ))
        });
    let retry = (
        ids(),
        (any::<u32>(), any::<u32>(), any::<u64>()),
        proptest::option::of(100_u16..600),
        open_enum::<AssistantErrorCategory>(ERROR_CATEGORIES),
    )
        .prop_map(
            |((uuid, session), (attempt, max_retries, delay), status, error)| {
                let mut message =
                    ApiRetryMessage::new(uuid, session, attempt, max_retries, delay, error);
                message.error_status = status;
                SystemMessage::ApiRetry(message)
            },
        );
    let denied = (ids(), text(), text(), json_object(), text()).prop_map(
        |((uuid, session), tool_name, tool_use_id, input, reason)| {
            SystemMessage::PermissionDenied(PermissionDeniedMessage::new(
                uuid,
                session,
                tool_name,
                tool_use_id,
                Value::Object(input),
                reason,
            ))
        },
    );
    let informational = (
        ids(),
        open_enum::<InfoLevel>(&["info", "warning"]),
        text(),
        proptest::option::of(text()),
        prop::collection::vec(text(), 0..3),
    )
        .prop_map(|((uuid, session), level, content, tag, keys)| {
            let mut message = InformationalMessage::new(uuid, session, level, content);
            message.tag = tag;
            message.keys = keys;
            SystemMessage::Informational(message)
        });
    let unknown = (unknown_string(&[]), uuid_text(), text(), json_object()).prop_map(
        |(subtype, uuid, session, mut object)| {
            object.insert("type".to_owned(), json!("system"));
            object.insert("subtype".to_owned(), json!(subtype));
            object.insert("uuid".to_owned(), json!(uuid));
            object.insert("session_id".to_owned(), json!(session));
            SystemMessage::Unknown(UnknownMessage::new(Value::Object(object)))
        },
    );
    prop_oneof![init, status, compact, retry, denied, informational, unknown]
        .prop_map(Message::System)
        .boxed()
}

/// Result messages: built through `ResultMessage::new` (valid subtype pairs only, C001-T-007) or
/// generated as JSON and read once (any subtype and terminal reason, as a reader may meet them).
pub fn result() -> BoxedStrategy<Message> {
    if written_only() {
        // oxigent writes only results built by the constructor.
        return constructed_result();
    }
    prop_oneof![constructed_result(), result_from_json()].boxed()
}

/// Results built by the constructor that pairs the subtype with the terminal reason.
pub fn constructed_result() -> BoxedStrategy<Message> {
    (
        (message_id(), session_id(), text()),
        proptest::option::of(open_enum::<TerminalReason>(TERMINAL_REASONS)),
        proptest::option::of(open_enum::<StopReason>(STOP_REASONS)),
        (usage(), any::<u64>(), any::<u32>(), 0.0_f64..1.0e6),
        prop::collection::vec(text(), 0..3),
        prop::collection::vec(message_id(), 0..3),
    )
        .prop_filter_map(
            "unknown terminal reason",
            |((uuid, session, text), terminal, stop, (usage, ms, turns, cost), errors, users)| {
                let mut result = ResultMessage::new(uuid, session, terminal, text).ok()?;
                result.stop_reason = stop;
                result.usage = usage;
                result.duration_ms = ms;
                result.num_turns = turns;
                result.total_cost_usd = cost;
                if result.subtype.is_error_subtype() {
                    result.errors.extend(errors);
                }
                result.user_message_uuids = users;
                Some(Message::Result(result))
            },
        )
        .boxed()
}

pub fn result_from_json() -> BoxedStrategy<Message> {
    let denial = (text(), text(), json_object(), text()).prop_map(|(name, id, input, reason)| {
        json!({"tool_name": name, "tool_use_id": id, "tool_input": input, "reason": reason})
    });
    let model_usage = (any::<[u64; 5]>(), 0.0_f64..1.0e6).prop_map(|(c, cost)| {
        json!({"input_tokens": c[0], "output_tokens": c[1], "cache_read_input_tokens": c[2],
               "cache_creation_input_tokens": c[3], "web_search_requests": c[4], "cost_usd": cost})
    });
    (
        (message_id(), session_id(), any::<bool>()),
        (
            prop::sample::select(RESULT_SUBTYPES).prop_map(str::to_owned),
            proptest::option::of(prop::sample::select(TERMINAL_REASONS).prop_map(str::to_owned)),
            proptest::option::of(prop::sample::select(STOP_REASONS).prop_map(str::to_owned)),
        ),
        (
            proptest::option::of(text()),
            prop::collection::vec(text(), 0..3),
            proptest::option::of(100_u16..600),
        ),
        (any::<u64>(), any::<u64>(), any::<u32>()),
        (
            usage_json(),
            prop::collection::btree_map(text(), model_usage, 0..3),
            0.0_f64..1.0e6,
        ),
        (
            prop::collection::vec(denial, 0..2),
            prop::collection::vec(message_id(), 0..3),
        ),
    )
        .prop_map(
            |(
                (uuid, session, is_error),
                (subtype, terminal, stop),
                (result, errors, status),
                (duration_ms, duration_api_ms, num_turns),
                (usage, model_usage, cost),
                (denials, user_uuids),
            )| {
                let mut object = json!({
                    "type": "result",
                    "subtype": subtype,
                    "uuid": uuid.to_string(),
                    "session_id": session.to_string(),
                    "is_error": is_error,
                    "duration_ms": duration_ms,
                    "duration_api_ms": duration_api_ms,
                    "num_turns": num_turns,
                    "usage": usage,
                    "model_usage": model_usage.into_iter().collect::<BTreeMap<_, _>>(),
                    "total_cost_usd": cost,
                    "permission_denials": denials,
                    "user_message_uuids": user_uuids.iter().map(ToString::to_string).collect::<Vec<_>>(),
                    "errors": errors,
                });
                let fields = object.as_object_mut().expect("object");
                for (key, value) in [
                    ("terminal_reason", terminal.map(Value::String)),
                    ("stop_reason", stop.map(Value::String)),
                    ("result", result.map(Value::String)),
                    ("api_error_status", status.map(Value::from)),
                ] {
                    if let Some(value) = value {
                        fields.insert(key.to_owned(), value);
                    }
                }
                Message::from_json(object).expect("generated result JSON reads")
            },
        )
    .boxed()
}

pub fn unknown_message() -> BoxedStrategy<Message> {
    (unknown_string(&[]), json_object())
        .prop_map(|(kind, mut object)| {
            object.insert("type".to_owned(), Value::String(kind));
            Message::Unknown(UnknownMessage::new(Value::Object(object)))
        })
        .boxed()
}

/// Messages of every variant and every system subtype of the public message enum.
pub fn message() -> BoxedStrategy<Message> {
    prop_oneof![
        assistant(),
        user(),
        system(),
        stream_event(),
        result(),
        unknown_message(),
    ]
    .boxed()
}

/// Messages of every known type and subtype (no unknown variant).
pub fn known_message() -> BoxedStrategy<Message> {
    message()
        .prop_filter("unknown variant", |m| {
            !matches!(
                m,
                Message::Unknown(_) | Message::System(SystemMessage::Unknown(_))
            )
        })
        .boxed()
}
