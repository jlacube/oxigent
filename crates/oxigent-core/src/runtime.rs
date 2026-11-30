//! Agent runtime: session task and turn engine (C001-COMP-003).

use oxigent_protocol::{MessageId, ResultMessage, SessionId, TerminalReason};

/// The result message of a turn ended by a failure that is neither a Messages API failure nor a
/// tool failure (C001-REQ-0145): subtype `error_during_execution`, `errors` describing the
/// failure, terminal reason `turn_setup_failed` when it happened before the turn's first model
/// request and none after it.
///
/// # Examples
///
/// ```
/// use oxigent_core::runtime::turn_failure_result;
/// use oxigent_protocol::{MessageId, ResultSubtype, SessionId, TerminalReason};
///
/// let result = turn_failure_result(
///     MessageId::new_random(),
///     SessionId::new_random(),
///     true,
///     "https_proxy: the value is not an http or https URL",
/// );
/// assert_eq!(result.subtype, ResultSubtype::ErrorDuringExecution);
/// assert_eq!(result.terminal_reason, Some(TerminalReason::TurnSetupFailed));
/// assert_eq!(result.errors, ["https_proxy: the value is not an http or https URL"]);
/// ```
#[must_use]
pub fn turn_failure_result(
    uuid: MessageId,
    session_id: SessionId,
    before_first_request: bool,
    error: &str,
) -> ResultMessage {
    let reason = before_first_request.then_some(TerminalReason::TurnSetupFailed);
    #[allow(clippy::expect_used)] // Invariant: both reasons pair with error_during_execution.
    ResultMessage::new(uuid, session_id, reason, error)
        .expect("turn_setup_failed and no terminal reason both pair with error_during_execution")
}

#[cfg(test)]
mod tests {
    use oxigent_protocol::ResultSubtype;

    use super::*;

    #[test]
    fn turn_failure_after_the_first_request_has_no_terminal_reason() {
        let result =
            turn_failure_result(MessageId::new_random(), SessionId::new_random(), false, "x");
        assert_eq!(result.subtype, ResultSubtype::ErrorDuringExecution);
        assert!(result.is_error);
        assert_eq!(result.terminal_reason, None);
        assert_eq!(result.errors, ["x"]);
        assert!(result.result.is_none());
    }
}
