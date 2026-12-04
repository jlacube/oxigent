//! Reading a transcript back into session state (C001-IF-009; C001-REQ-0912 to C001-REQ-0915,
//! C001-REQ-0917, C001-REQ-0929; C001-T-069).
//!
//! A resumed or continued session starts from what its transcript records: the history from the
//! last compaction on, the last system prompt, and the working directory, model, permission mode
//! and cumulative usage of the last `turn_end` record. A final line without `\n`, the record a
//! kill cut short, is not read (C001-IF-009); every complete line must be a JSON object, or the
//! transcript is unreadable (ERR-SES-004).

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use oxigent_protocol::{ModelUsage, PermissionMode};
use serde_json::{Value, json};

use crate::tools::dispatch::ToolCall;

/// The session state a transcript records.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Restored {
    /// The conversation in Messages API shape, from the last compaction summary on.
    pub history: Vec<Value>,
    /// The last recorded system prompt (C001-REQ-1105).
    pub system_prompt: Option<String>,
    /// The configuration digest recorded with that prompt (C001-REQ-1105).
    pub system_prompt_digest: Option<String>,
    /// The canonical working directory: that of the last `turn_end` record, else of
    /// `session_start` (C001-REQ-0929).
    pub cwd: String,
    /// The model of the last `turn_end` record, else of the last response (C001-REQ-0913).
    pub model: Option<String>,
    /// The permission mode of the last `turn_end` record (C001-REQ-0913).
    pub permission_mode: Option<PermissionMode>,
    /// The cumulative usage and cost per model of the last `turn_end` record (C001-REQ-0915).
    pub model_usage: BTreeMap<String, ModelUsage>,
}

impl Restored {
    /// The tool calls of the last response that no tool result answers: the calls a killed
    /// process left running, closed with an interrupted result and never rerun (C001-REQ-0917).
    #[must_use]
    pub fn dangling(&self) -> Vec<ToolCall> {
        match self.history.last() {
            Some(last) if last["role"] == "assistant" => crate::session::turn::tool_calls(
                last["content"].as_array().map_or(&[], Vec::as_slice),
            ),
            _ => Vec::new(),
        }
    }
}

/// The history message that stands for a compaction summary (C001-REQ-1003, C001-REQ-1010).
#[must_use]
pub fn summary_message(summary: &str) -> Value {
    json!({"role": "user", "content": [{"type": "text", "text": format!("{SUMMARY_PREFACE}{summary}")}]})
}

/// The line that introduces a compaction summary in the history.
pub const SUMMARY_PREFACE: &str =
    "This session continues from an earlier conversation, which was summarised to save context:

";

/// Reads the transcript at `path`.
///
/// # Errors
///
/// The I/O error of the read, or [`io::ErrorKind::InvalidData`] for a complete line that is no
/// JSON object.
pub fn read_blocking(path: &Path) -> io::Result<Restored> {
    let bytes = std::fs::read(path)?;
    parse(&bytes)
}

/// Rebuilds the state from the transcript's bytes.
///
/// # Errors
///
/// [`io::ErrorKind::InvalidData`] for a complete line that is no JSON object.
pub fn parse(bytes: &[u8]) -> io::Result<Restored> {
    let mut restored = Restored::default();
    let complete = match bytes.iter().rposition(|b| *b == b'\n') {
        Some(end) => &bytes[..end],
        None => &[][..],
    };
    for (number, line) in complete.split(|b| *b == b'\n').enumerate() {
        let record: Value = serde_json::from_slice(line)
            .ok()
            .filter(Value::is_object)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("line {} is no transcript record", number + 1),
                )
            })?;
        apply(&mut restored, record);
    }
    Ok(restored)
}

fn apply(restored: &mut Restored, mut record: Value) {
    let text = |v: &Value| v.as_str().map(str::to_owned);
    match record["kind"].as_str() {
        Some("session_start") => {
            if let Some(cwd) = text(&record["cwd"]) {
                restored.cwd = cwd;
            }
        }
        Some("system_prompt") => {
            restored.system_prompt = text(&record["text"]);
            restored.system_prompt_digest = text(&record["config_digest"]);
        }
        Some("message") => {
            if record["role"] == "assistant"
                && let Some(model) = text(&record["model"])
            {
                restored.model = Some(model);
            }
            let role = record["role"].take();
            let content = record["content"].take();
            restored
                .history
                .push(json!({"role": role, "content": content}));
        }
        Some("compaction") => {
            // The tail the live compaction kept, rebuilt by the same rule (C001-T-074).
            let history = std::mem::take(&mut restored.history);
            let start = crate::context::compact::tail_start(&history).unwrap_or(0);
            restored.history = crate::context::compact::compacted(
                record["summary"].as_str().unwrap_or_default(),
                &history[start..],
            );
        }
        Some("turn_end") => {
            if let Some(cwd) = text(&record["cwd"]) {
                restored.cwd = cwd;
            }
            if let Some(model) = text(&record["model"]) {
                restored.model = Some(model);
            }
            if let Ok(mode) = serde_json::from_value(record["permission_mode"].take()) {
                restored.permission_mode = Some(mode);
            }
            if let Ok(usage) = serde_json::from_value(record["model_usage"].take()) {
                restored.model_usage = usage;
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(v: &Value) -> Vec<u8> {
        super::super::record::line(v)
    }

    #[test]
    fn restore_skips_a_cut_final_line_and_rejects_a_bad_complete_one() {
        let mut bytes = line(&json!({"kind": "session_start", "cwd": "/a"}));
        bytes.extend_from_slice(b"{\"kind\":\"mess");
        assert_eq!(parse(&bytes).unwrap().cwd, "/a");
        bytes.push(b'\n');
        assert_eq!(
            parse(&bytes).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn restore_starts_the_history_at_the_last_compaction() {
        let mut bytes = Vec::new();
        for record in [
            json!({"kind": "message", "role": "user", "content": [{"type": "text", "text": "1"}]}),
            json!({"kind": "compaction", "summary": "S1"}),
            json!({"kind": "message", "role": "user", "content": [{"type": "text", "text": "2"}]}),
            json!({"kind": "compaction", "summary": "S2"}),
            json!({"kind": "message", "role": "user", "content": [{"type": "text", "text": "3"}]}),
        ] {
            bytes.extend(line(&record));
        }
        // The user message before each compaction is the prompt it kept as its tail (C001-T-074):
        // "2" stays after S2; "1", before S1, is summarised away by S2.
        let history = parse(&bytes).unwrap().history;
        let texts: Vec<&str> = history
            .iter()
            .map(|m| m["content"][0]["text"].as_str().unwrap())
            .collect();
        assert_eq!(history[0], summary_message("S2"));
        assert_eq!(texts[1..], ["2", "3"]);
    }

    #[test]
    fn restore_keeps_no_tail_after_a_finished_turn() {
        let mut bytes = Vec::new();
        for record in [
            json!({"kind": "message", "role": "user", "content": [{"type": "text", "text": "1"}]}),
            json!({"kind": "message", "role": "assistant", "content": [{"type": "text", "text": "a"}]}),
            json!({"kind": "compaction", "summary": "S"}),
            json!({"kind": "message", "role": "user", "content": [{"type": "text", "text": "2"}]}),
        ] {
            bytes.extend(line(&record));
        }
        let history = parse(&bytes).unwrap().history;
        assert_eq!(history.len(), 2);
        assert_eq!(history[0], summary_message("S"));
    }

    #[test]
    fn restore_finds_the_dangling_calls_of_the_last_response() {
        let call = json!({"type": "tool_use", "id": "t1", "name": "Bash", "input": {}});
        let bytes = line(&json!({"kind": "message", "role": "assistant", "content": [call]}));
        let calls = parse(&bytes).unwrap().dangling();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "t1");
        let mut answered = bytes.clone();
        answered.extend(line(
            &json!({"kind": "message", "role": "user", "content": []}),
        ));
        assert!(parse(&answered).unwrap().dangling().is_empty());
    }
}
