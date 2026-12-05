//! Client-side compaction (C001-REQ-1001 to C001-REQ-1005, C001-REQ-1010 to C001-REQ-1013;
//! `40-domain/state-machines.md` §6; C001-T-074).
//!
//! The conversation is split into the history to summarise and the tail that stays: the latest
//! user message, with the assistant message whose tool calls it answers when it holds tool
//! results, so that every tool result keeps its call. The history goes to the session's current
//! model with the compaction prompt appended, through the Messages API and no beta feature; the
//! summary then stands for it, followed by the tail.

use serde_json::{Value, json};

use crate::store::restore::summary_message;

/// The compaction prompt file, header line included.
const PROMPT_FILE: &str = include_str!("../../prompts/compaction.md");

/// The version identifier of the compaction prompt.
pub const PROMPT_VERSION: &str = "compaction/1";

/// The compaction prompt, without its header line (C001-REQ-1003).
#[must_use]
pub fn prompt_text() -> &'static str {
    let after = PROMPT_FILE.split_once('\n').map_or("", |(_, rest)| rest);
    after.strip_suffix('\n').unwrap_or(after)
}

/// The header line of the prompt file, which names its version.
#[must_use]
pub fn prompt_header() -> &'static str {
    PROMPT_FILE.lines().next().unwrap_or("")
}

/// Where the tail of `conversation` starts: the latest user message, or the assistant message
/// before it when that user message answers tool calls. A conversation that ends with an
/// assistant message has an empty tail. `None` when nothing comes before the tail, so there is no
/// history to compact (C001-REQ-1013).
///
/// The rule is deterministic, so a resume that replays a `compaction` record rebuilds the same
/// tail from the history it holds at that record (C001-REQ-0912).
#[must_use]
pub fn tail_start(conversation: &[Value]) -> Option<usize> {
    let last = conversation.last()?;
    if last["role"] != "user" {
        return Some(conversation.len());
    }
    let last_user = conversation.len() - 1;
    let answers_calls = conversation[last_user]["content"]
        .as_array()
        .is_some_and(|blocks| blocks.iter().any(|b| b["type"] == "tool_result"));
    let start =
        if answers_calls && last_user > 0 && conversation[last_user - 1]["role"] == "assistant" {
            last_user - 1
        } else {
            last_user
        };
    (start > 0).then_some(start)
}

/// The messages of the summary request: the history, then the compaction prompt as the last user
/// content, joined to the history's last message when that is a user message.
#[must_use]
pub fn summary_request_messages(history: &[Value]) -> Vec<Value> {
    let prompt = json!({"type": "text", "text": prompt_text()});
    let mut messages = history.to_vec();
    match messages.last_mut() {
        Some(last) if last["role"] == "user" => {
            let mut content = match &last["content"] {
                Value::Array(blocks) => blocks.clone(),
                Value::String(text) => vec![json!({"type": "text", "text": text})],
                _ => Vec::new(),
            };
            content.push(prompt);
            last["content"] = Value::Array(content);
        }
        _ => messages.push(json!({"role": "user", "content": [prompt]})),
    }
    messages
}

/// The text of a summary response: its text blocks, joined; `None` when it holds no text.
#[must_use]
pub fn summary_text(blocks: &[Value]) -> Option<String> {
    let text: Vec<&str> = blocks
        .iter()
        .filter(|b| b["type"] == "text")
        .filter_map(|b| b["text"].as_str())
        .collect();
    let joined = text.join("\n\n");
    (!joined.trim().is_empty()).then_some(joined)
}

/// The compacted conversation: the summary message, then the tail.
#[must_use]
pub fn compacted(summary: &str, tail: &[Value]) -> Vec<Value> {
    std::iter::once(summary_message(summary))
        .chain(tail.iter().cloned())
        .collect()
}

/// Whether an API failure is the rejection of a prompt that exceeds the context window
/// (C001-REQ-1011): HTTP 400 or 413 whose message says the prompt is too long.
#[must_use]
pub fn is_prompt_too_long(status: u16, message: &str) -> bool {
    matches!(status, 400 | 413) && message.to_ascii_lowercase().contains("prompt is too long")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(text: &str) -> Value {
        json!({"role": "user", "content": [{"type": "text", "text": text}]})
    }

    fn assistant(text: &str) -> Value {
        json!({"role": "assistant", "content": [{"type": "text", "text": text}]})
    }

    #[test]
    fn the_prompt_names_its_version() {
        assert!(prompt_header().contains("compaction, version 1"));
        assert!(!prompt_text().contains("oxigent prompt:"));
    }

    #[test]
    fn the_tail_keeps_the_latest_user_message_and_the_calls_it_answers() {
        let prompt_tail = [user("H1"), assistant("H2"), user("H3")];
        assert_eq!(tail_start(&prompt_tail), Some(2));
        let calls = [
            user("H1"),
            assistant("H2"),
            user("go"),
            json!({"role": "assistant", "content": [{"type": "tool_use", "id": "t", "name": "Read", "input": {}}]}),
            json!({"role": "user", "content": [{"type": "tool_result", "tool_use_id": "t", "content": "x"}]}),
        ];
        assert_eq!(tail_start(&calls), Some(3));
        assert_eq!(tail_start(&[user("only")]), None);
    }

    #[test]
    fn the_prompt_joins_a_final_user_message() {
        let messages = summary_request_messages(&[user("H1"), assistant("H2")]);
        assert_eq!(messages.len(), 3);
        let messages = summary_request_messages(&[user("H1")]);
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0]["content"][1]["text"], prompt_text());
    }

    #[test]
    fn prompt_too_long_rejections_are_recognised() {
        assert!(is_prompt_too_long(
            400,
            "prompt is too long: 210000 tokens > 200000 maximum"
        ));
        assert!(!is_prompt_too_long(400, "invalid model"));
        assert!(!is_prompt_too_long(500, "prompt is too long"));
    }
}
