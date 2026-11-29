//! C001-TC-002: JSON round trip and forward compatibility of the message enum (C001-T-006).
//!
//! Covers C001-TS-01032 (each system subtype has its own variant), C001-TS-01033 (unknown types,
//! subtypes and fields deserialise), C001-TS-01034 (10 000 generated messages of every variant and
//! subtype round-trip through JSON text) and C001-TS-01035 (unknown variants and non-ASCII text
//! round-trip), plus the protocol side of C001-TS-01031, C001-TS-01038 and C001-TS-01039 (one arm
//! per variant; every message identified; identifiers unique across threads). The session-level
//! parts of those three scenarios run in C001-TC-017 (C001-T-019). C001-T-007 adds results built
//! by `ResultMessage::new` to the generators and a round trip of generated permission updates.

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
fn text() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        Just(String::new()),
        Just("Grüße 👋".to_owned()),
        "[a-z]{1,12}",
    ]
}

fn uuid_text() -> impl Strategy<Value = String> {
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

fn session_id() -> impl Strategy<Value = SessionId> {
    uuid_text().prop_map(|text| text.parse().expect("generated UUID text parses"))
}

fn message_id() -> impl Strategy<Value = MessageId> {
    uuid_text().prop_map(|text| text.parse().expect("generated UUID text parses"))
}

/// Arbitrary JSON, nested up to three levels, with finite numbers only (JSON has no others).
fn json_value() -> BoxedStrategy<Value> {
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
fn json_object() -> BoxedStrategy<Map<String, Value>> {
    prop::collection::btree_map("f_[a-z0-9_]{0,10}", json_value(), 0..4)
        .prop_map(|entries| entries.into_iter().collect())
        .boxed()
}

/// A string that is not one of the `known` values: an `Other` value of an open enum.
fn unknown_string(known: &'static [&'static str]) -> impl Strategy<Value = String> {
    "x_[a-z_]{0,12}".prop_filter("collides with a known value", move |s| {
        !known.contains(&s.as_str())
    })
}

/// A value of an open string enum: one of the `known` strings or an unknown one.
fn open_enum<T: DeserializeOwned + std::fmt::Debug>(
    known: &'static [&'static str],
) -> impl Strategy<Value = T> {
    prop_oneof![
        prop::sample::select(known).prop_map(str::to_owned),
        unknown_string(known),
    ]
    .prop_map(|text| serde_json::from_value(Value::String(text)).expect("strings always read"))
}

const STOP_REASONS: &[&str] = &[
    "end_turn",
    "tool_use",
    "max_tokens",
    "stop_sequence",
    "pause_turn",
    "refusal",
    "model_context_window_exceeded",
];
const ERROR_CATEGORIES: &[&str] = &[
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
const TOOL_ERROR_KINDS: &[&str] = &[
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
const PERMISSION_MODES: &[&str] = &["default", "acceptEdits", "dontAsk", "bypassPermissions"];
const CREDENTIAL_SOURCES: &[&str] = &[
    "option:bearer_token",
    "option:api_key",
    "option:key_helper",
    "env:ANTHROPIC_AUTH_TOKEN",
    "env:ANTHROPIC_API_KEY",
    "settings:apiKeyHelper",
];
const RESULT_SUBTYPES: &[&str] = &[
    "success",
    "error_max_turns",
    "error_max_budget_usd",
    "error_during_execution",
];
const TERMINAL_REASONS: &[&str] = &[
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
const MEDIA_TYPES: &[&str] = &["image/png", "image/jpeg", "image/gif", "image/webp"];
const EVENT_TYPES: &[&str] = &[
    "message_start",
    "content_block_start",
    "content_block_delta",
    "content_block_stop",
    "message_delta",
    "message_stop",
];

fn usage() -> impl Strategy<Value = Usage> {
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

fn usage_json() -> impl Strategy<Value = Value> {
    usage().prop_map(|usage| serde_json::to_value(usage).expect("serialises"))
}

/// An object tagged with an unknown `type`, with arbitrary other fields.
fn unknown_block() -> BoxedStrategy<Value> {
    (unknown_string(&[]), json_object())
        .prop_map(|(kind, mut object)| {
            object.insert("type".to_owned(), Value::String(kind));
            Value::Object(object)
        })
        .boxed()
}

fn content_block() -> BoxedStrategy<ContentBlock> {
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

fn image_source() -> BoxedStrategy<ImageSource> {
    (
        prop::sample::select(MEDIA_TYPES),
        "[A-Za-z0-9+/]{0,40}={0,2}",
    )
        .prop_map(|(media_type, data)| ImageSource::new(media_type, data))
        .boxed()
}

fn tool_result() -> BoxedStrategy<ToolResultBlock> {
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

fn user_content_block() -> BoxedStrategy<UserContentBlock> {
    prop_oneof![
        text().prop_map(|text| UserContentBlock::Text { text }),
        image_source().prop_map(|source| UserContentBlock::Image { source }),
        tool_result().prop_map(UserContentBlock::ToolResult),
        unknown_block().prop_map(UserContentBlock::Unknown),
    ]
    .boxed()
}

fn assistant() -> BoxedStrategy<Message> {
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

fn user() -> BoxedStrategy<Message> {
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

fn stream_event() -> BoxedStrategy<Message> {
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
            message.parent_tool_use_id = parent;
            Message::StreamEvent(message)
        })
        .boxed()
}

fn system() -> BoxedStrategy<Message> {
    let ids = || (message_id(), session_id());
    let init = (
        ids(),
        (text(), text(), text()),
        open_enum::<PermissionMode>(PERMISSION_MODES),
        open_enum::<CredentialSource>(CREDENTIAL_SOURCES),
        prop::collection::vec(text(), 0..4),
    )
        .prop_map(
            |((uuid, session), (cwd, model, version), mode, source, tools)| {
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
fn result() -> BoxedStrategy<Message> {
    prop_oneof![constructed_result(), result_from_json()].boxed()
}

/// Results built by the constructor that pairs the subtype with the terminal reason.
fn constructed_result() -> BoxedStrategy<Message> {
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

fn result_from_json() -> BoxedStrategy<Message> {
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

fn unknown_message() -> BoxedStrategy<Message> {
    (unknown_string(&[]), json_object())
        .prop_map(|(kind, mut object)| {
            object.insert("type".to_owned(), Value::String(kind));
            Message::Unknown(UnknownMessage::new(Value::Object(object)))
        })
        .boxed()
}

/// Messages of every variant and every system subtype of the public message enum.
fn message() -> BoxedStrategy<Message> {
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
fn known_message() -> BoxedStrategy<Message> {
    message()
        .prop_filter("unknown variant", |m| {
            !matches!(
                m,
                Message::Unknown(_) | Message::System(SystemMessage::Unknown(_))
            )
        })
        .boxed()
}

// ---------------------------------------------------------------------------------------------
// C001-TS-01034, C001-TS-01033 (properties)
// ---------------------------------------------------------------------------------------------

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    /// C001-TS-01034: 10 000 generated messages of every variant and subtype round-trip through
    /// JSON text.
    #[test]
    fn ts_01034_generated_messages_of_every_variant_round_trip(original in message()) {
        let text = serde_json::to_string(&original).expect("serialises");
        let read: Message = serde_json::from_str(&text).expect("deserialises");
        prop_assert_eq!(&read, &original);
        prop_assert_eq!(Message::from_json(original.to_json()).expect("reads"), original);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    /// C001-TS-01033 (a new field), generalised: unknown fields of known messages are tolerated,
    /// leave the known fields unchanged and are written back unchanged (C001-REQ-0118).
    #[test]
    fn ts_01033_unknown_fields_are_tolerated_and_kept(
        original in known_message(),
        extra in prop::collection::btree_map("future_[a-z_]{1,10}", json_value(), 1..4),
    ) {
        let mut json = original.to_json();
        let object = json.as_object_mut().expect("messages are objects");
        for (key, value) in &extra {
            object.insert(key.clone(), value.clone());
        }
        let read = Message::from_json(json.clone()).expect("unknown fields are tolerated");
        let written = read.to_json();
        prop_assert_eq!(&written, &json);
        let mut known = written;
        for key in extra.keys() {
            known.as_object_mut().expect("object").remove(key);
        }
        prop_assert_eq!(Message::from_json(known).expect("reads"), original);
    }

    /// C001-TS-01033 (a new type, a new subtype), generalised: arbitrary unknown types and system
    /// subtypes read as the unknown variant holding the JSON unchanged.
    #[test]
    fn ts_01033_unknown_types_and_subtypes_keep_their_json(
        kind in unknown_string(&["assistant", "user", "system", "stream_event", "result"]),
        subtype in unknown_string(&[]),
        fields in json_object(),
    ) {
        let mut object = fields.clone();
        object.insert("type".to_owned(), json!(kind));
        let raw = Value::Object(object);
        let read = Message::from_json(raw.clone()).expect("unknown type reads");
        prop_assert_eq!(&read, &Message::Unknown(UnknownMessage::new(raw.clone())));
        prop_assert_eq!(read.to_json(), raw);

        let mut object = fields;
        object.insert("type".to_owned(), json!("system"));
        object.insert("subtype".to_owned(), json!(subtype));
        let raw = Value::Object(object);
        let read = Message::from_json(raw.clone()).expect("unknown subtype reads");
        prop_assert_eq!(
            &read,
            &Message::System(SystemMessage::Unknown(UnknownMessage::new(raw.clone())))
        );
        prop_assert_eq!(read.to_json(), raw);
    }
}

// ---------------------------------------------------------------------------------------------
// C001-TS-01033 (examples)
// ---------------------------------------------------------------------------------------------

const UUID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";
const SESSION: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

fn assistant_fixture() -> Value {
    json!({
        "type": "assistant",
        "uuid": UUID,
        "session_id": SESSION,
        "message": {
            "id": "msg_01",
            "model": "claude-sonnet-4-5",
            "role": "assistant",
            "content": [{"type": "text", "text": "Hello"}],
            "stop_reason": "end_turn",
            "usage": {"input_tokens": 10, "output_tokens": 2, "cache_read_input_tokens": 0,
                      "cache_creation_input_tokens": 0, "web_search_requests": 0}
        },
        "parent_tool_use_id": null
    })
}

#[test]
fn ts_01033_a_new_type_reads_as_the_unknown_message_variant() {
    let fixture = json!({"type":"future_type","uuid":"u1","session_id":"s1","x":1});
    let message = Message::from_json(fixture.clone()).expect("no error");
    assert_eq!(
        message,
        Message::Unknown(UnknownMessage::new(fixture.clone()))
    );
    let Message::Unknown(unknown) = &message else {
        panic!("{message:?}")
    };
    assert_eq!(unknown.raw, fixture);
}

#[test]
fn ts_01033_a_new_subtype_reads_as_the_unknown_message_variant() {
    let fixture = json!({"type":"system","subtype":"future_subtype","uuid":"u1","session_id":"s1"});
    let message = Message::from_json(fixture.clone()).expect("no error");
    let Message::System(SystemMessage::Unknown(unknown)) = &message else {
        panic!("{message:?}")
    };
    assert_eq!(unknown.raw, fixture);
}

#[test]
fn ts_01033_a_new_field_leaves_the_known_fields_unchanged() {
    let plain = Message::from_json(assistant_fixture()).expect("reads");
    let mut fixture = assistant_fixture();
    fixture["future_field"] = json!(true);
    let message = Message::from_json(fixture.clone()).expect("no error");
    let (Message::Assistant(with_field), Message::Assistant(without)) = (&message, &plain) else {
        panic!("{message:?}")
    };
    assert_eq!(with_field.uuid, without.uuid);
    assert_eq!(with_field.session_id, without.session_id);
    assert_eq!(with_field.message, without.message);
    assert_eq!(with_field.parent_tool_use_id, without.parent_tool_use_id);
    assert_eq!(with_field.error, without.error);
    assert_eq!(message.to_json(), fixture, "the new field is written back");
}

// ---------------------------------------------------------------------------------------------
// C001-TS-01035
// ---------------------------------------------------------------------------------------------

fn text_round_trip(message: &Message) -> Message {
    let text = serde_json::to_string(message).expect("serialises");
    serde_json::from_str(&text).expect("deserialises")
}

#[test]
fn ts_01035_unknown_variants_and_non_ascii_text_round_trip() {
    let unknown = Message::Unknown(UnknownMessage::new(json!({"type":"future_type","n":1})));
    assert_eq!(text_round_trip(&unknown), unknown);

    let ids = (MessageId::new_random(), SessionId::new_random());
    let greeting = ContentBlock::Text {
        text: "Grüße 👋".to_owned(),
    };
    let empty = ContentBlock::Text {
        text: String::new(),
    };
    for content in [
        vec![greeting.clone()],
        vec![empty.clone()],
        vec![greeting, empty],
    ] {
        let api = ApiAssistantMessage::new("msg_01", "claude-sonnet-4-5", content);
        let assistant = Message::Assistant(AssistantMessage::new(ids.0, ids.1, api));
        assert_eq!(text_round_trip(&assistant), assistant);
    }
}

// ---------------------------------------------------------------------------------------------
// C001-TS-01032
// ---------------------------------------------------------------------------------------------

/// Fixtures in the documented message format (C001-IF-003).
fn system_fixture(subtype: &str) -> Value {
    let mut fixture = match subtype {
        "init" => json!({
            "cwd": "/tmp/proj", "model": "claude-sonnet-4-5", "permission_mode": "default",
            "tools": ["Read", "echo"], "credential_source": "option:api_key",
            "oxigent_version": "0.1.0"
        }),
        "status" => json!({"status": "compacting", "permission_mode": "acceptEdits"}),
        "compact_boundary" => json!({"compact_metadata": {"trigger": "auto", "pre_tokens": 1000}}),
        "api_retry" => json!({
            "attempt": 1, "max_retries": 10, "retry_delay_ms": 500, "error_status": 529,
            "error": "overloaded"
        }),
        "permission_denied" => json!({
            "tool_name": "Bash", "tool_use_id": "toolu_01", "tool_input": {"command": "ls"},
            "reason": "denied by rule"
        }),
        "informational" => json!({
            "level": "warning", "content": "Some settings are not in effect",
            "tag": "settings_not_in_effect", "keys": ["hooks"]
        }),
        other => panic!("no fixture for {other}"),
    };
    let object = fixture.as_object_mut().expect("object");
    object.insert("type".to_owned(), json!("system"));
    object.insert("subtype".to_owned(), json!(subtype));
    object.insert("uuid".to_owned(), json!(UUID));
    object.insert("session_id".to_owned(), json!(SESSION));
    fixture
}

#[test]
fn ts_01032_each_system_subtype_has_its_own_variant() {
    for subtype in [
        "init",
        "status",
        "compact_boundary",
        "api_retry",
        "permission_denied",
        "informational",
    ] {
        let fixture = system_fixture(subtype);
        let message =
            Message::from_json(fixture.clone()).unwrap_or_else(|e| panic!("{subtype}: {e}"));
        let Message::System(system) = &message else {
            panic!("{subtype}: {message:?}")
        };
        let matched = match system {
            SystemMessage::Init(_) => "init",
            SystemMessage::Status(_) => "status",
            SystemMessage::CompactBoundary(_) => "compact_boundary",
            SystemMessage::ApiRetry(_) => "api_retry",
            SystemMessage::PermissionDenied(_) => "permission_denied",
            SystemMessage::Informational(_) => "informational",
            SystemMessage::Unknown(_) => "unknown",
            _ => "a variant added later",
        };
        assert_eq!(matched, subtype);
        assert_eq!(
            message.to_json(),
            fixture,
            "{subtype} writes back unchanged"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// C001-TS-01031, C001-TS-01038, C001-TS-01039 (protocol side)
// ---------------------------------------------------------------------------------------------

/// One arm per variant and the unknown-message arm, as an application writes it (C001-TS-01031).
fn arm(message: &Message) -> &'static str {
    match message {
        Message::System(SystemMessage::Init(_)) => "system init",
        Message::System(_) => "system",
        Message::StreamEvent(_) => "stream event",
        Message::Assistant(_) => "assistant",
        Message::User(user)
            if user
                .message
                .content
                .iter()
                .any(|block| matches!(block, UserContentBlock::ToolResult(_))) =>
        {
            "user with tool result"
        }
        Message::User(_) => "user",
        Message::Result(_) => "result",
        Message::Unknown(_) => "unknown",
        _ => "a variant added later",
    }
}

#[test]
fn ts_01031_a_tool_using_session_hits_one_arm_per_variant() {
    let session = SessionId::new_random();
    let id = MessageId::new_random;
    let init = InitMessage::new(
        id(),
        session,
        "/tmp/proj",
        "claude-sonnet-4-5",
        PermissionMode::Default,
        CredentialSource::ApiKeyOption,
        "0.1.0",
    );
    let call = ContentBlock::ToolUse {
        id: "toolu_01".into(),
        name: "echo".into(),
        input: json!({"text": "hi"}),
    };
    let result_block = ToolResultBlock::new(
        "toolu_01",
        vec![ToolResultContent::Text { text: "hi".into() }],
        false,
    );
    let result = json!({
        "type": "result", "subtype": "success", "uuid": id().to_string(),
        "session_id": session.to_string(), "is_error": false, "terminal_reason": "completed",
        "result": "Done", "duration_ms": 1, "duration_api_ms": 1, "num_turns": 2,
        "usage": {}, "model_usage": {}, "total_cost_usd": 0.0, "permission_denials": [],
        "user_message_uuids": []
    });
    let stream = [
        Message::System(SystemMessage::Init(init)),
        Message::StreamEvent(StreamEventMessage::new(
            id(),
            session,
            json!({"type": "message_start"}),
        )),
        Message::Assistant(AssistantMessage::new(
            id(),
            session,
            ApiAssistantMessage::new("msg_01", "claude-sonnet-4-5", vec![call]),
        )),
        Message::User(UserMessage::new(
            id(),
            session,
            ApiUserMessage::new(vec![UserContentBlock::ToolResult(result_block)]),
        )),
        Message::Result(match Message::from_json(result).expect("reads") {
            Message::Result(result) => result,
            other => panic!("{other:?}"),
        }),
    ];
    let hit: Vec<&str> = stream
        .iter()
        .map(|message| arm(&text_round_trip(message)))
        .collect();
    assert_eq!(
        hit,
        [
            "system init",
            "stream event",
            "assistant",
            "user with tool result",
            "result"
        ]
    );
    assert!(!hit.contains(&"unknown"));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    /// C001-TS-01038 (protocol side): every known message reports its session ID and message ID,
    /// and both keep their text form through JSON.
    #[test]
    fn ts_01038_every_known_message_is_identified(message in known_message()) {
        let session = message.session_id().expect("known messages carry a session ID");
        let uuid = message.uuid().expect("known messages carry a message ID");
        let json = message.to_json();
        prop_assert_eq!(&json["session_id"], &json!(session.to_string()));
        prop_assert_eq!(&json["uuid"], &json!(uuid.to_string()));
        prop_assert_eq!(uuid.to_string().parse::<MessageId>().expect("parses"), uuid);
    }
}

/// C001-TS-01038, C001-TS-01039 (protocol side): identifiers generated on several threads at the
/// same time are all distinct and all parse as version-4 UUIDs.
#[test]
fn ts_01039_identifiers_from_concurrent_threads_are_distinct() {
    let handles: Vec<_> = (0..8)
        .map(|_| {
            std::thread::spawn(|| {
                (0..5_000)
                    .map(|_| (SessionId::new_random(), MessageId::new_random()))
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let mut sessions = HashSet::new();
    let mut messages = HashSet::new();
    for handle in handles {
        for (session, message) in handle.join().expect("thread finishes") {
            let text = message.to_string();
            assert_eq!(text.as_bytes()[14], b'4', "{text}");
            assert!(sessions.insert(session), "duplicate session ID {session}");
            assert!(messages.insert(message), "duplicate message ID {message}");
        }
    }
    assert_eq!(sessions.len(), 40_000);
    assert_eq!(messages.len(), 40_000);
}

// ---------------------------------------------------------------------------------------------
// Permission updates (C001-T-007): not part of the message enum, round-tripped on their own
// ---------------------------------------------------------------------------------------------

fn permission_rule() -> BoxedStrategy<PermissionRule> {
    (
        prop_oneof![Just("*".to_owned()), "[A-Za-z0-9_-]{1,64}"],
        proptest::option::of(any::<String>().prop_filter("empty specifier", |s| !s.is_empty())),
    )
        .prop_map(|(tool, specifier)| PermissionRule::new(tool, specifier).expect("valid parts"))
        .boxed()
}

fn permission_update() -> BoxedStrategy<PermissionUpdate> {
    let behavior = prop::sample::select(vec![
        RuleBehavior::Allow,
        RuleBehavior::Ask,
        RuleBehavior::Deny,
    ]);
    let rules = prop::collection::vec(permission_rule(), 0..4);
    let dirs = prop::collection::vec(text().prop_map(std::path::PathBuf::from), 0..3).boxed();
    let kind = prop_oneof![
        (behavior.clone(), rules.clone())
            .prop_map(|(behavior, rules)| PermissionUpdateKind::AddRules { behavior, rules }),
        (behavior.clone(), rules.clone())
            .prop_map(|(behavior, rules)| PermissionUpdateKind::ReplaceRules { behavior, rules }),
        (behavior, rules)
            .prop_map(|(behavior, rules)| PermissionUpdateKind::RemoveRules { behavior, rules }),
        open_enum::<PermissionMode>(PERMISSION_MODES)
            .prop_map(|mode| PermissionUpdateKind::SetMode { mode }),
        dirs.clone()
            .prop_map(|directories| PermissionUpdateKind::AddDirectories { directories }),
        dirs.prop_map(|directories| PermissionUpdateKind::RemoveDirectories { directories }),
    ];
    let destination = prop::sample::select(vec![
        UpdateDestination::Session,
        UpdateDestination::Project,
        UpdateDestination::Local,
        UpdateDestination::User,
    ]);
    (kind, destination)
        .prop_map(|(kind, destination)| PermissionUpdate::new(kind, destination))
        .boxed()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    /// Every permission update kind, behavior and destination round-trips through JSON text.
    #[test]
    fn generated_permission_updates_round_trip(original in permission_update()) {
        let text = serde_json::to_string(&original).expect("serialises");
        let read: PermissionUpdate = serde_json::from_str(&text).expect("deserialises");
        prop_assert_eq!(read, original);
    }
}
