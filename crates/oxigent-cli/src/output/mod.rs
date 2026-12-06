//! Renderers of a run's messages on standard output (C001-IF-004 "Output"). Standard output
//! carries only results; warnings, errors and prompts go to standard error (C001-REQ-1208).

pub mod control_tracker;
pub mod json;
pub mod jsonl;
pub mod text;

use oxigent::Message;

use crate::args::OutputFormat;

/// The standard-output text of one message in `format`; `None` when the format writes nothing
/// for it.
pub fn render(format: OutputFormat, message: &Message) -> Option<String> {
    match (format, message) {
        (OutputFormat::Text, Message::Result(result)) => text::render(result),
        (OutputFormat::Json, Message::Result(_)) => Some(json::render(message)),
        (OutputFormat::Jsonl, _) => Some(jsonl::render(message)),
        _ => None,
    }
}
