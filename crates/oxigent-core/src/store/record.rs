//! Transcript records (C001-IF-009, `transcript-record.schema.json`, format version 1; C001-T-067).
//!
//! Each function returns one record as a JSON object, ready to be written as one line of the
//! transcript (C001-REQ-0905). The `ts` field is the current time in RFC 3339 form (UTC).

use std::collections::BTreeMap;
use std::time::SystemTime;

use oxigent_protocol::{
    MessageId, ModelUsage, PermissionMode, ResultSubtype, SessionId, StopReason, TerminalReason,
    Usage,
};
use serde_json::{Map, Value, json};

use crate::session::init::OXIGENT_VERSION;
use crate::trust::rfc3339_utc;

/// The record format version.
pub const VERSION: u64 = 1;

/// Where a message record comes from (C001-IF-009 `origin`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// User input.
    Prompt,
    /// Project context or re-injected file content.
    Context,
    /// The results of one response's tool calls.
    ToolResults,
    /// The synthetic results of an interrupt (C001-REQ-0138, C001-REQ-0917).
    Interrupted,
    /// A complete model response.
    Response,
}

impl Origin {
    /// The JSON value.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Prompt => "prompt",
            Self::Context => "context",
            Self::ToolResults => "tool_results",
            Self::Interrupted => "interrupted",
            Self::Response => "response",
        }
    }
}

/// The response facts of an assistant message record.
#[derive(Debug, Clone, PartialEq)]
pub struct ResponseFacts {
    /// The Messages API message ID.
    pub api_message_id: String,
    /// The model that answered.
    pub model: String,
    /// The stop reason, when the response gave one.
    pub stop_reason: Option<StopReason>,
    /// The response's usage.
    pub usage: Usage,
}

/// The session metadata of a `turn_end` record (C001-REQ-0904).
#[derive(Debug, Clone, PartialEq)]
pub struct TurnEndFacts {
    /// The UUID of the turn's result message.
    pub result_uuid: MessageId,
    /// The result subtype.
    pub subtype: ResultSubtype,
    /// The terminal reason, when the result has one.
    pub terminal_reason: Option<TerminalReason>,
    /// The canonical primary working directory.
    pub cwd: String,
    /// The model of the session at the end of the turn.
    pub model: String,
    /// The permission mode at the end of the turn.
    pub permission_mode: PermissionMode,
    /// The cumulative per-model usage and cost of the session.
    pub model_usage: BTreeMap<String, ModelUsage>,
    /// The cumulative cost of the session.
    pub total_cost_usd: f64,
}

fn base(kind: &str, session_id: SessionId) -> Map<String, Value> {
    let mut record = Map::new();
    record.insert("v".into(), json!(VERSION));
    record.insert("kind".into(), json!(kind));
    record.insert("ts".into(), json!(rfc3339_utc(SystemTime::now())));
    record.insert("session_id".into(), json!(session_id.to_string()));
    record
}

/// The JSON form of a protocol value.
macro_rules! to_value {
    ($value:expr) => {
        serde_json::to_value($value).unwrap_or(Value::Null)
    };
}

/// The first record of every transcript.
#[must_use]
pub fn session_start(session_id: SessionId, cwd: &str) -> Value {
    let mut record = base("session_start", session_id);
    record.insert("oxigent_version".into(), json!(OXIGENT_VERSION));
    record.insert("cwd".into(), json!(cwd));
    Value::Object(record)
}

/// The system prompt text sent from the session's first request on (C001-REQ-1105), with the
/// lowercase hex digest of its configuration.
#[must_use]
pub fn system_prompt(session_id: SessionId, text: &str, config_digest: &str) -> Value {
    let mut record = base("system_prompt", session_id);
    record.insert("text".into(), json!(text));
    record.insert("config_digest".into(), json!(config_digest));
    Value::Object(record)
}

/// Whether `line` (without its `\n`) is a complete `session_start` record: the rule that makes a
/// file a transcript (C001-IF-010 §4).
#[must_use]
pub fn is_session_start(line: &[u8]) -> bool {
    serde_json::from_slice::<Value>(line).is_ok_and(|v| {
        v["kind"] == "session_start" && v["v"] == VERSION && v["session_id"].is_string()
    })
}

/// One completed conversation message in Messages API shape (C001-REQ-0903). `response` is given
/// for an assistant message (role `assistant`, origin `response`) and absent for a user message.
#[must_use]
pub fn message(
    session_id: SessionId,
    uuid: MessageId,
    origin: Origin,
    content: &[Value],
    response: Option<&ResponseFacts>,
) -> Value {
    let mut record = base("message", session_id);
    record.insert("uuid".into(), json!(uuid.to_string()));
    let role = if response.is_some() {
        "assistant"
    } else {
        "user"
    };
    record.insert("role".into(), json!(role));
    record.insert("origin".into(), json!(origin.as_str()));
    record.insert("content".into(), Value::Array(content.to_vec()));
    if let Some(facts) = response {
        record.insert("api_message_id".into(), json!(facts.api_message_id));
        record.insert("model".into(), json!(facts.model));
        if let Some(stop) = &facts.stop_reason {
            record.insert("stop_reason".into(), to_value!(stop));
        }
        record.insert("usage".into(), to_value!(&facts.usage));
    }
    Value::Object(record)
}

/// The session metadata at the end of a turn (C001-REQ-0904).
#[must_use]
pub fn turn_end(session_id: SessionId, facts: &TurnEndFacts) -> Value {
    let mut record = base("turn_end", session_id);
    record.insert("result_uuid".into(), json!(facts.result_uuid.to_string()));
    record.insert("subtype".into(), to_value!(&facts.subtype));
    if let Some(reason) = &facts.terminal_reason {
        record.insert("terminal_reason".into(), to_value!(reason));
    }
    record.insert("cwd".into(), json!(facts.cwd));
    record.insert("model".into(), json!(facts.model));
    record.insert("permission_mode".into(), to_value!(&facts.permission_mode));
    record.insert("model_usage".into(), to_value!(&facts.model_usage));
    record.insert("total_cost_usd".into(), json!(facts.total_cost_usd));
    Value::Object(record)
}

/// The compact boundary and the summary of a completed compaction (C001-REQ-1010): `boundary_uuid`
/// is the UUID of the compact-boundary message, `trigger` is `auto` or `manual`.
#[must_use]
pub fn compaction(
    session_id: SessionId,
    boundary_uuid: oxigent_protocol::MessageId,
    trigger: &str,
    pre_tokens: u64,
    summary: &str,
) -> Value {
    let mut record = base("compaction", session_id);
    record.insert("boundary_uuid".into(), json!(boundary_uuid.to_string()));
    record.insert("trigger".into(), json!(trigger));
    record.insert("pre_tokens".into(), json!(pre_tokens));
    record.insert("summary".into(), json!(summary));
    Value::Object(record)
}

/// One line of the transcript: the record's JSON text and `\n`.
#[must_use]
pub fn line(record: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(record).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_lines_end_with_one_newline_and_hold_no_other() {
        let session = SessionId::new_random();
        let text = json!({"type": "text", "text": "a\nb"});
        let bytes = line(&message(
            session,
            MessageId::new_random(),
            Origin::Prompt,
            &[text],
            None,
        ));
        assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 1);
        assert_eq!(bytes.last(), Some(&b'\n'));
    }

    #[test]
    fn record_message_roles_follow_the_response_facts() {
        let session = SessionId::new_random();
        let user = message(
            session,
            MessageId::new_random(),
            Origin::ToolResults,
            &[json!({})],
            None,
        );
        assert_eq!(user["role"], "user");
        assert!(user.get("model").is_none());
        let facts = ResponseFacts {
            api_message_id: "msg_1".into(),
            model: "m".into(),
            stop_reason: Some(StopReason::EndTurn),
            usage: Usage::default(),
        };
        let assistant = message(
            session,
            MessageId::new_random(),
            Origin::Response,
            &[json!({})],
            Some(&facts),
        );
        assert_eq!(assistant["role"], "assistant");
        assert_eq!(assistant["origin"], "response");
        assert_eq!(assistant["stop_reason"], "end_turn");
    }
}
