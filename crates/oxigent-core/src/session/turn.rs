//! Turn driver helpers (C001-REQ-0104 to C001-REQ-0110, C001-REQ-0138, C001-REQ-0220;
//! `state-machines.md` §1; C001-T-023).
//!
//! What a response's stop reason means for the turn, the tool calls of a response, and the
//! Messages API form of tool results.

use oxigent_protocol::{StopReason, ToolResultBlock, ToolResultContent};
use serde_json::{Value, json};

use crate::tools::dispatch::{INTERRUPTED_TEXT, ToolCall};

/// What the driver does after a response.
#[derive(Debug, Clone, PartialEq)]
pub enum Next {
    /// Run the response's tool calls, then send the next request (C001-REQ-0104).
    RunTools,
    /// Resend with the paused content unchanged (C001-REQ-0108).
    Continue,
    /// The turn ends with `success` and terminal reason `completed`.
    Complete,
    /// The turn ends with `error_during_execution`, no terminal reason, and this text
    /// (C001-REQ-0110).
    Fail(String),
}

/// The next step after a response that stopped for `stop_reason`.
///
/// `max_tokens` and `refusal` end the turn without running calls (C001-REQ-0107,
/// C001-REQ-0109); a fallback model for a refusal is C001-T-025's.
///
/// # Examples
///
/// ```
/// use oxigent_core::session::turn::{next_step, Next};
/// use oxigent_protocol::StopReason;
///
/// assert_eq!(next_step(Some(&StopReason::ToolUse)), Next::RunTools);
/// assert_eq!(next_step(Some(&StopReason::MaxTokens)), Next::Complete);
/// assert!(matches!(next_step(Some(&StopReason::Other("x".into()))), Next::Fail(_)));
/// ```
#[must_use]
pub fn next_step(stop_reason: Option<&StopReason>) -> Next {
    match stop_reason {
        Some(StopReason::ToolUse) => Next::RunTools,
        Some(StopReason::PauseTurn) => Next::Continue,
        Some(
            StopReason::EndTurn
            | StopReason::StopSequence
            | StopReason::MaxTokens
            | StopReason::Refusal,
        ) => Next::Complete,
        Some(StopReason::Other(other)) => Next::Fail(format!("unknown stop reason {other}")),
        Some(StopReason::ModelContextWindowExceeded) => {
            Next::Fail("the response exceeded the model's context window".to_owned())
        }
        // `StopReason` is non-exhaustive.
        Some(other) => Next::Fail(format!(
            "unhandled stop reason {}",
            serde_json::to_value(other)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default()
        )),
        None => Next::Fail("the response ended without a stop reason".to_owned()),
    }
}

/// The `tool_use` blocks of a response's raw content, in order.
#[must_use]
pub fn tool_calls(blocks: &[Value]) -> Vec<ToolCall> {
    blocks
        .iter()
        .filter(|b| b["type"] == "tool_use")
        .map(|b| ToolCall {
            id: b["id"].as_str().unwrap_or_default().to_owned(),
            name: b["name"].as_str().unwrap_or_default().to_owned(),
            input: b.get("input").cloned().unwrap_or_else(|| json!({})),
        })
        .collect()
}

/// A tool result in Messages API form: `{type, tool_use_id, content, is_error}`; the error kind
/// stays out of the request.
#[must_use]
pub fn tool_result_json(block: &ToolResultBlock) -> Value {
    let content: Vec<Value> = block
        .content
        .iter()
        .map(|c| match c {
            ToolResultContent::Text { text } => json!({"type": "text", "text": text}),
            ToolResultContent::Image { source } => json!({
                "type": "image",
                "source": {"type": "base64", "media_type": source.media_type, "data": source.data}
            }),
            // Content types added later pass as their JSON.
            other => serde_json::to_value(other).unwrap_or(Value::Null),
        })
        .collect();
    json!({
        "type": "tool_result",
        "tool_use_id": block.tool_use_id,
        "content": content,
        "is_error": block.is_error,
    })
}

/// The error results recorded for calls that end the turn unanswered (C001-REQ-0138).
#[must_use]
pub fn unanswered(calls: &[ToolCall]) -> Vec<ToolResultBlock> {
    unanswered_with(calls, INTERRUPTED_TEXT)
}

/// As [`unanswered`], with a text that names why the calls were not run (C001-REQ-0138: the
/// truncated response, the max-turns limit, the exhausted budget).
#[must_use]
pub fn unanswered_with(calls: &[ToolCall], text: &str) -> Vec<ToolResultBlock> {
    calls
        .iter()
        .map(|c| {
            let mut block = ToolResultBlock::new(
                &c.id,
                vec![ToolResultContent::Text {
                    text: text.to_owned(),
                }],
                true,
            );
            block.error_kind = Some(oxigent_protocol::ToolErrorKind::Interrupted);
            block
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use oxigent_protocol::ImageSource;

    use super::*;

    #[test]
    fn turn_tool_calls_and_result_json() {
        let blocks = vec![
            json!({"type": "text", "text": "hi"}),
            json!({"type": "tool_use", "id": "t1", "name": "echo", "input": {"text": "a"}}),
            json!({"type": "tool_use", "id": "t2", "name": "echo"}),
        ];
        let calls = tool_calls(&blocks);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[1].input, json!({}));
        let mut block = ToolResultBlock::new(
            "t1",
            vec![
                ToolResultContent::Text { text: "a".into() },
                ToolResultContent::Image {
                    source: ImageSource::new("image/png", "AA=="),
                },
            ],
            false,
        );
        block.error_kind = Some(oxigent_protocol::ToolErrorKind::Timeout);
        assert_eq!(
            tool_result_json(&block),
            json!({"type": "tool_result", "tool_use_id": "t1", "is_error": false, "content": [
                {"type": "text", "text": "a"},
                {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "AA=="}}
            ]})
        );
        let unanswered = unanswered(&calls);
        assert!(unanswered.iter().all(|b| b.is_error));
    }

    #[test]
    fn turn_next_step_by_stop_reason() {
        assert_eq!(next_step(Some(&StopReason::PauseTurn)), Next::Continue);
        for done in [
            StopReason::EndTurn,
            StopReason::StopSequence,
            StopReason::Refusal,
        ] {
            assert_eq!(next_step(Some(&done)), Next::Complete);
        }
        assert!(matches!(next_step(None), Next::Fail(_)));
        let Next::Fail(text) = next_step(Some(&StopReason::Other("future_reason".into()))) else {
            panic!("fail");
        };
        assert!(text.contains("future_reason"));
    }
}
