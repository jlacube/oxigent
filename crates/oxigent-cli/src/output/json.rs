//! The `json` format (C001-IF-004 "Output", C001-IF-005; C001-REQ-1206): for each turn, error
//! results included, one line holding the turn's result message as one JSON object.

use oxigent::Message;

/// One line holding the result message as one JSON object (newlines inside strings escaped).
pub fn render(result: &Message) -> String {
    format!("{}\n", result.to_json())
}
