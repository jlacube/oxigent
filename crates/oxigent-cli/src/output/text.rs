//! The `text` format (C001-IF-004 "Output"; C001-REQ-1202): for a result whose `is_error` is
//! false, the `result` text unchanged followed by a line feed; nothing for an error result, which
//! is reported on standard error only.

use oxigent::ResultMessage;

/// The standard-output text of one turn result.
pub fn render(result: &ResultMessage) -> Option<String> {
    if result.is_error {
        return None;
    }
    let text = result.result.as_deref().unwrap_or_default();
    Some(format!("{text}\n"))
}
