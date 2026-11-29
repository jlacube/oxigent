//! Assistant messages from raw stream events (C001-REQ-0121, C001-IF-014 §5; C001-T-019).
//!
//! Content blocks are built from `content_block_start` and their deltas; at each
//! `content_block_stop` the complete block becomes one assistant message. `message_start` and
//! `message_delta` give the response ID, model, usage and stop reason.

use std::collections::BTreeMap;

use oxigent_protocol::{
    ApiAssistantMessage, AssistantMessage, ContentBlock, MessageId, SessionId, StopReason, Usage,
};
use serde_json::{Map, Value};

use oxigent_model::seam::RawEvent;
use oxigent_model::usage::ResponseUsage;

/// One block being built.
#[derive(Debug, Default)]
struct OpenBlock {
    block: Map<String, Value>,
    partial_json: String,
}

/// Builds the assistant messages of one response.
#[derive(Debug)]
pub struct Assembler {
    session_id: SessionId,
    usage: ResponseUsage,
    open: BTreeMap<u64, OpenBlock>,
    blocks: Vec<ContentBlock>,
    raw: Vec<Value>,
    stop_reason: Option<StopReason>,
    stopped: bool,
}

impl Assembler {
    /// An assembler for one response of `session_id`.
    #[must_use]
    pub fn new(session_id: SessionId) -> Self {
        Self {
            session_id,
            usage: ResponseUsage::default(),
            open: BTreeMap::new(),
            blocks: Vec::new(),
            raw: Vec::new(),
            stop_reason: None,
            stopped: false,
        }
    }

    /// Feeds one event; returns the assistant message it completes, if any.
    pub fn push(&mut self, event: &RawEvent) -> Option<AssistantMessage> {
        self.usage.observe(event);
        let data = &event.data;
        let index = data.get("index").and_then(Value::as_u64).unwrap_or(0);
        match event.event.as_str() {
            "content_block_start" => {
                let block = data
                    .get("content_block")
                    .and_then(Value::as_object)
                    .cloned()
                    .unwrap_or_default();
                self.open.insert(
                    index,
                    OpenBlock {
                        block,
                        partial_json: String::new(),
                    },
                );
                None
            }
            "content_block_delta" => {
                let open = self.open.entry(index).or_default();
                let delta = &data["delta"];
                let append = |block: &mut Map<String, Value>, key: &str, text: &str| {
                    let current = block.get(key).and_then(Value::as_str).unwrap_or_default();
                    block.insert(key.to_owned(), Value::String(format!("{current}{text}")));
                };
                match delta.get("type").and_then(Value::as_str) {
                    Some("text_delta") => {
                        append(
                            &mut open.block,
                            "text",
                            delta["text"].as_str().unwrap_or_default(),
                        );
                    }
                    Some("thinking_delta") => append(
                        &mut open.block,
                        "thinking",
                        delta["thinking"].as_str().unwrap_or_default(),
                    ),
                    Some("signature_delta") => append(
                        &mut open.block,
                        "signature",
                        delta["signature"].as_str().unwrap_or_default(),
                    ),
                    Some("input_json_delta") => {
                        open.partial_json
                            .push_str(delta["partial_json"].as_str().unwrap_or_default());
                    }
                    // Unknown delta types are passed on as stream events only (C001-REQ-0123).
                    _ => {}
                }
                None
            }
            "content_block_stop" => {
                let open = self.open.remove(&index)?;
                let (raw, block) = finish(open);
                self.raw.push(raw);
                self.blocks.push(block.clone());
                Some(self.message(block))
            }
            "message_delta" => {
                if let Some(reason) = data["delta"].get("stop_reason").filter(|r| !r.is_null()) {
                    self.stop_reason = serde_json::from_value(reason.clone()).ok();
                }
                None
            }
            "message_stop" => {
                self.stopped = true;
                None
            }
            _ => None,
        }
    }

    fn message(&self, block: ContentBlock) -> AssistantMessage {
        let mut api = ApiAssistantMessage::new(
            self.usage.id.clone().unwrap_or_default(),
            self.usage.model.clone().unwrap_or_default(),
            vec![block],
        );
        api.usage = Some(self.usage.usage);
        AssistantMessage::new(MessageId::new_random(), self.session_id, api)
    }

    /// The response's message ID, model and usage so far.
    #[must_use]
    pub fn usage(&self) -> &ResponseUsage {
        &self.usage
    }

    /// The stop reason, once `message_delta` gave it.
    #[must_use]
    pub fn stop_reason(&self) -> Option<&StopReason> {
        self.stop_reason.as_ref()
    }

    /// Whether `message_stop` arrived.
    #[must_use]
    pub fn stopped(&self) -> bool {
        self.stopped
    }

    /// Every completed block, in order: the assistant turn of the conversation.
    #[must_use]
    pub fn blocks(&self) -> &[ContentBlock] {
        &self.blocks
    }

    /// Every completed block as it arrived (JSON), for the conversation: sent back unchanged in
    /// later requests, thinking signatures included (C001-REQ-0220, C001-REQ-0108).
    #[must_use]
    pub fn raw_blocks(&self) -> &[Value] {
        &self.raw
    }

    /// The text of the completed text blocks, joined.
    #[must_use]
    pub fn text(&self) -> String {
        self.blocks
            .iter()
            .filter_map(|b| match b {
                ContentBlock::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// The response's usage.
    #[must_use]
    pub fn response_usage(&self) -> Usage {
        self.usage.usage
    }
}

fn finish(open: OpenBlock) -> (Value, ContentBlock) {
    let mut block = open.block;
    if block.get("type").and_then(Value::as_str) == Some("tool_use") {
        let input = if open.partial_json.trim().is_empty() {
            block
                .get("input")
                .cloned()
                .unwrap_or(Value::Object(Map::new()))
        } else {
            serde_json::from_str(&open.partial_json).unwrap_or(Value::String(open.partial_json))
        };
        block.insert("input".to_owned(), input);
    }
    let value = Value::Object(block);
    let typed = serde_json::from_value(value.clone())
        .unwrap_or_else(|_| ContentBlock::Unknown(value.clone()));
    (value, typed)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn events(sse: &str) -> Vec<RawEvent> {
        let mut parser = oxigent_model::sse::SseParser::new();
        parser
            .push(sse.as_bytes())
            .into_iter()
            .map(|e| e.into_raw().expect("JSON"))
            .collect()
    }

    #[test]
    fn assemble_text_response() {
        let mut a = Assembler::new(SessionId::new_random());
        let out: Vec<AssistantMessage> =
            events(include_str!("../../../oxigent-it/fixtures/sse/text.sse"))
                .iter()
                .filter_map(|e| a.push(e))
                .collect();
        assert_eq!(out.len(), 1);
        assert_eq!(
            out[0].message.content,
            vec![ContentBlock::Text {
                text: "Hello, world".into()
            }]
        );
        assert_eq!(out[0].message.id, "msg_01");
        assert_eq!(a.stop_reason(), Some(&StopReason::EndTurn));
        assert!(a.stopped());
        assert_eq!(a.text(), "Hello, world");
        assert_eq!(a.response_usage().output_tokens, 4);
    }

    #[test]
    fn assemble_tool_use_and_thinking_blocks() {
        let mut a = Assembler::new(SessionId::new_random());
        let out: Vec<AssistantMessage> = events(include_str!(
            "../../../oxigent-it/fixtures/sse/tool_use.sse"
        ))
        .iter()
        .filter_map(|e| a.push(e))
        .collect();
        assert_eq!(out.len(), 2, "one assistant message per block");
        assert_eq!(
            out[1].message.content,
            vec![ContentBlock::ToolUse {
                id: "toolu_01".into(),
                name: "Bash".into(),
                input: json!({"command": "echo hi"})
            }]
        );
        assert_eq!(a.stop_reason(), Some(&StopReason::ToolUse));

        let mut t = Assembler::new(SessionId::new_random());
        let blocks: Vec<AssistantMessage> = events(include_str!(
            "../../../oxigent-it/fixtures/sse/thinking.sse"
        ))
        .iter()
        .filter_map(|e| t.push(e))
        .collect();
        assert!(matches!(
            &blocks[0].message.content[0],
            ContentBlock::Thinking { thinking, signature } if thinking == "Let me think." && signature == "EqQBCgIYAhIM"
        ));
    }

    #[test]
    fn assemble_unknown_blocks_and_deltas_pass_through() {
        let mut a = Assembler::new(SessionId::new_random());
        let out: Vec<AssistantMessage> = events(include_str!(
            "../../../oxigent-it/fixtures/sse/unknown_events.sse"
        ))
        .iter()
        .filter_map(|e| a.push(e))
        .collect();
        assert_eq!(out.len(), 2);
        assert_eq!(
            out[0].message.content,
            vec![ContentBlock::Text { text: "ok".into() }]
        );
        assert!(
            matches!(&out[1].message.content[0], ContentBlock::Unknown(v) if v["type"] == "future_block")
        );
    }
}
