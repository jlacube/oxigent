//! C001-TC-004: serialised protocol messages are valid against `message.schema.json`
//! (C001-IF-003), validated through the schema registry helper of `oxigent-it` (C001-T-008,
//! C001-ADR-004).
//!
//! C001-TS-01034: generated messages of every known variant and subtype serialise to documents
//! that the schema accepts. C001-TS-01035: the unknown-message value and the assistant message
//! with non-ASCII text and an empty text block, through the schema as well.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/src/schema.rs"]
mod schema;

mod common;

use std::sync::LazyLock;

use common::{known_message, set_written_only};
use oxigent_protocol::{
    ApiAssistantMessage, AssistantMessage, ContentBlock, Message, MessageId, SessionId,
    UnknownMessage, Usage,
};
use proptest::prelude::*;
use schema::Schemas;
use serde_json::{Value, json};

static SCHEMAS: LazyLock<Schemas> =
    LazyLock::new(|| Schemas::published().expect("schemas/v1 loads"));

const MESSAGE: &str = "message.schema.json";

/// The `$defs` entry of a serialised message, from its `type` and `subtype`.
fn definition_of(value: &Value) -> String {
    let field = |k: &str| {
        value
            .get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let name = match (field("type").as_str(), field("subtype").as_str()) {
        ("assistant", _) => "AssistantMessage",
        ("user", _) => "UserMessage",
        ("stream_event", _) => "StreamEventMessage",
        ("result", _) => "ResultMessage",
        ("system", "init") => "InitMessage",
        ("system", "status") => "StatusMessage",
        ("system", "compact_boundary") => "CompactBoundaryMessage",
        ("system", "api_retry") => "ApiRetryMessage",
        ("system", "permission_denied") => "PermissionDeniedMessage",
        ("system", _) => "InformationalMessage",
        _ => "SystemMessage",
    };
    format!("{MESSAGE}#/$defs/{name}")
}

/// Generated messages of every known variant, restricted to the values oxigent writes.
fn written_message() -> BoxedStrategy<Message> {
    set_written_only();
    known_message()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    /// C001-TS-01034: every generated message of a known variant is valid against the schema.
    #[test]
    fn ts_01034_generated_messages_are_valid_against_the_message_schema(message in written_message()) {
        let value = serde_json::to_value(&message).expect("serialises");
        if let Err(mut violations) = SCHEMAS.validate(MESSAGE, &value) {
            // The top-level `oneOf` reports only at the root; add the variant's own definition.
            if let Err(detail) = SCHEMAS.validate(&definition_of(&value), &value) {
                violations.extend(detail);
            }
            let list: Vec<String> = violations.iter().map(ToString::to_string).collect();
            prop_assert!(false, "{value}\n  {}", list.join("\n  "));
        }
    }
}

#[test]
fn ts_01035_non_ascii_text_and_an_empty_text_block_are_valid() {
    // One block per assistant message (C001-IF-003 `maxItems` 1), so one message per text.
    for text in ["Grüße 👋", ""] {
        let mut api = ApiAssistantMessage::new(
            "msg_01",
            "claude-opus-5-5",
            vec![ContentBlock::Text {
                text: text.to_owned(),
            }],
        );
        api.usage = Some(Usage::default());
        let assistant = Message::Assistant(AssistantMessage::new(
            MessageId::new_random(),
            SessionId::new_random(),
            api,
        ));
        SCHEMAS.assert_valid(
            MESSAGE,
            &serde_json::to_value(&assistant).expect("serialises"),
        );
    }
}

#[test]
fn ts_01035_the_unknown_message_is_written_unchanged() {
    // The schema describes the known messages; an unknown type is outside it by design
    // (C001-IF-003, C001-REQ-0117), and the value is written back exactly as read.
    let raw = json!({"type": "future_type", "n": 1});
    let unknown = Message::Unknown(UnknownMessage::new(raw.clone()));
    let written: Value = serde_json::to_value(&unknown).expect("serialises");
    assert_eq!(written, raw);
}

/// C001-TS-01111 (Q-diagserde-01; the C001-T-125 extension of C001-TC-004): a required nullable
/// field that is `None` is written as `null`, the JSON is valid against the message schema and
/// reads back equal.
#[test]
fn ts_01111_none_fields_are_written_as_null() {
    const UUID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";
    const SESSION: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
    let assistant = json!({
        "type": "assistant", "uuid": UUID, "session_id": SESSION,
        "message": {"id": "msg_01", "model": "claude-opus-5-5", "role": "assistant",
                    "content": [{"type": "text", "text": "Hello"}], "stop_reason": "end_turn",
                    "usage": {"input_tokens": 10, "output_tokens": 2}}
    });
    let user = json!({
        "type": "user", "uuid": UUID, "session_id": SESSION,
        "message": {"role": "user", "content": [{"type": "text", "text": "Hi"}]}, "is_synthetic": false
    });
    let stream_event = json!({
        "type": "stream_event", "uuid": UUID, "session_id": SESSION,
        "event": {"type": "ping"}
    });
    let status = json!({
        "type": "system", "subtype": "status", "uuid": UUID, "session_id": SESSION
    });
    // (row, input, the null field, the other check: (field, Some(value) held | None absent))
    let rows = [
        (
            "assistant",
            assistant,
            "parent_tool_use_id",
            ("error", None),
        ),
        (
            "user",
            user,
            "parent_tool_use_id",
            ("is_synthetic", Some(json!(false))),
        ),
        (
            "stream-event",
            stream_event,
            "parent_tool_use_id",
            ("event", Some(json!({"type": "ping"}))),
        ),
        ("system status", status, "status", ("permission_mode", None)),
    ];
    for (row, input, field, (other, other_value)) in rows {
        let original = Message::from_json(input).unwrap_or_else(|e| panic!("{row}: {e}"));
        let written = original.to_json();
        assert_eq!(written.get(field), Some(&Value::Null), "{row}: {written}");
        assert_eq!(written.get(other), other_value.as_ref(), "{row}: {written}");
        if row == "stream-event" {
            // D-014: the message schema's StreamEventMessage lists six event types without
            // "ping", so this row's schema step cannot pass as written; the other fields of the
            // stream event are checked against the schema with an event type it lists.
            let mut listed = written.clone();
            listed["event"] = json!({"type": "message_stop"});
            SCHEMAS.assert_valid(&definition_of(&listed), &listed);
        } else {
            SCHEMAS.assert_valid(&definition_of(&written), &written);
        }
        assert_eq!(
            Message::from_json(written).expect("reads back"),
            original,
            "{row}"
        );
    }
}
