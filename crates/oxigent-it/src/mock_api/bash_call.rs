//! A scripted Bash call for the mock server: the `tool_use` fixture with the given command.

use serde_json::json;

use super::fixtures;

/// The SSE text of a response whose `tool_use` block calls Bash with `command` (and the timeout
/// in milliseconds, when given).
#[must_use]
pub fn bash_call(command: &str, timeout_ms: Option<u64>) -> String {
    let mut input = json!({"command": command});
    if let Some(ms) = timeout_ms {
        input["timeout"] = json!(ms);
    }
    let whole = json!({
        "type": "content_block_delta",
        "index": 1,
        "delta": {"type": "input_json_delta", "partial_json": input.to_string()}
    });
    let empty = json!({
        "type": "content_block_delta",
        "index": 1,
        "delta": {"type": "input_json_delta", "partial_json": ""}
    });
    let mut deltas = 0;
    fixtures::TOOL_USE
        .lines()
        .map(|line| {
            if line.starts_with("data: ") && line.contains("\"input_json_delta\"") {
                deltas += 1;
                let data = if deltas == 1 { &whole } else { &empty };
                format!("data: {data}")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}
