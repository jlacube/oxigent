//! The JSON-lines format (C001-IF-004 "Output", C001-IF-006; C001-REQ-1207): every message of the
//! run, one JSON object per line in production order, serialised as C001-IF-003.

use oxigent::Message;

/// One line holding `message` as one JSON object.
pub fn render(message: &Message) -> String {
    format!("{}\n", message.to_json())
}
