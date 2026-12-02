//! C001-TC-002: JSON round trip and forward compatibility of the message enum (C001-T-006).
//!
//! Covers C001-TS-01032 (each system subtype has its own variant), C001-TS-01033 (unknown types,
//! subtypes and fields deserialise), C001-TS-01034 (10 000 generated messages of every variant and
//! subtype round-trip through JSON text) and C001-TS-01035 (unknown variants and non-ASCII text
//! round-trip), plus the protocol side of C001-TS-01031, C001-TS-01038 and C001-TS-01039 (one arm
//! per variant; every message identified; identifiers unique across threads). The session-level
//! parts of those three scenarios run in C001-TC-017 (C001-T-019). C001-T-007 adds results built
//! by `ResultMessage::new` to the generators and a round trip of generated permission updates.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::collections::HashSet;

use common::*;
use oxigent_protocol::{
    ApiAssistantMessage, ApiUserMessage, AssistantMessage, ContentBlock, CredentialSource,
    InitMessage, Message, MessageId, PermissionMode, PermissionRule, PermissionUpdate,
    PermissionUpdateKind, RuleBehavior, SessionId, StreamEventMessage, SystemMessage,
    ToolResultBlock, ToolResultContent, UnknownMessage, UpdateDestination, UserContentBlock,
    UserMessage,
};
use proptest::prelude::*;
use serde_json::{Value, json};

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

#[test]
fn ts_01033_a_new_tool_result_content_item_reads_as_an_unknown_user_block() {
    // The row added by the spec revision of 2026-12-02 (Q-serdeasbuilt-01).
    let block = json!({"type": "tool_result", "tool_use_id": "toolu_1",
                       "content": [{"type": "future_item", "x": 1}]});
    let fixture = json!({
        "type": "user",
        "uuid": UUID,
        "session_id": SESSION,
        "message": {"role": "user", "content": [block.clone()]},
        "parent_tool_use_id": null
    });
    let message = Message::from_json(fixture).expect("no error");
    let Message::User(user) = &message else {
        panic!("{message:?}")
    };
    let content = format!("{:?}", user.message);
    assert!(content.contains("Unknown"), "{content}");
    let written = message.to_json();
    assert_eq!(
        written["message"]["content"][0], block,
        "the whole block is kept"
    );
    let reread = Message::from_json(written).expect("reads back");
    assert_eq!(reread, message);
}

// ---------------------------------------------------------------------------------------------
// C001-TS-01110 (Q-serdeasbuilt-01): unknown fields kept on message-level structs only
// ---------------------------------------------------------------------------------------------

#[test]
fn ts_01110_unknown_fields_are_kept_on_message_level_structs_only() {
    let known = assistant_fixture();
    // (place, the JSON pointer of the object, kept)
    let rows = [
        ("the message object", "", true),
        ("the inner API message object", "/message", true),
        ("its text content block", "/message/content/0", false),
        ("its usage object", "/message/usage", false),
    ];
    for (place, pointer, kept) in rows {
        let mut fixture = known.clone();
        fixture
            .pointer_mut(pointer)
            .and_then(Value::as_object_mut)
            .unwrap_or_else(|| panic!("{place}"))
            .insert("future_field".into(), json!(true));
        let written = Message::from_json(fixture).expect("reads").to_json();
        let object = written
            .pointer(pointer)
            .and_then(Value::as_object)
            .unwrap_or_else(|| panic!("{place}: {written}"));
        assert_eq!(
            object.get("future_field"),
            kept.then_some(&json!(true)),
            "{place}: {written}"
        );
        // Every known field of the written JSON equals the fixture's.
        let mut without = written.clone();
        if let Some(o) = without.pointer_mut(pointer).and_then(Value::as_object_mut) {
            o.remove("future_field");
        }
        assert_eq!(without, known, "{place}");
    }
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
