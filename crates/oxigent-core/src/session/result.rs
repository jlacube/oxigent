//! The result message of a turn (C001-REQ-0127 to C001-REQ-0131; C001-T-019).
//!
//! The subtype and the error flag follow the terminal reason through
//! `ResultMessage::new` (C001-IF-002 §5); the outcome fields come from the turn's statistics.

use std::collections::BTreeMap;
use std::time::Duration;

use oxigent_protocol::{
    MessageId, ModelUsage, PermissionDenial, ResultMessage, SessionId, StopReason, TerminalReason,
    Usage,
};

use crate::runtime::turn_failure_result;

/// How a turn ended.
#[derive(Debug, Clone, PartialEq)]
pub struct TurnOutcome {
    /// The terminal reason; `None` for a failure after the first request (C001-REQ-0145) or an
    /// unknown stop reason (C001-REQ-0110).
    pub terminal_reason: Option<TerminalReason>,
    /// The final text for a success, the error text otherwise.
    pub text: String,
    /// The stop reason of the last response, when there was one.
    pub stop_reason: Option<StopReason>,
    /// The HTTP status of a failed request, 400 and above (C001-REQ-0225).
    pub api_error_status: Option<u16>,
}

/// The statistics of a turn and its session.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TurnStats {
    /// Wall time of the turn.
    pub duration: Duration,
    /// Time spent in model requests.
    pub duration_api: Duration,
    /// Model requests of the turn.
    pub num_turns: u32,
    /// The turn's usage sums (C001-REQ-0230).
    pub usage: Usage,
    /// The session's cumulative usage and cost per model (C001-REQ-0231).
    pub model_usage: BTreeMap<String, ModelUsage>,
    /// The session's total estimated cost (C001-REQ-0232).
    pub total_cost_usd: f64,
    /// The user messages the turn answered (C001-REQ-0114).
    pub user_message_uuids: Vec<MessageId>,
    /// The calls the permission engine denied during the turn (C001-REQ-0766).
    pub permission_denials: Vec<PermissionDenial>,
}

/// The one result message of a turn.
///
/// # Examples
///
/// ```
/// use oxigent_core::session::result::{build_result, TurnOutcome, TurnStats};
/// use oxigent_protocol::{ResultSubtype, SessionId, TerminalReason};
///
/// let result = build_result(SessionId::new_random(), &TurnOutcome {
///     terminal_reason: Some(TerminalReason::Completed),
///     text: "Hello".into(),
///     stop_reason: None,
///     api_error_status: None,
/// }, &TurnStats::default());
/// assert_eq!(result.subtype, ResultSubtype::Success);
/// assert_eq!(result.result.as_deref(), Some("Hello"));
/// ```
#[must_use]
pub fn build_result(
    session_id: SessionId,
    outcome: &TurnOutcome,
    stats: &TurnStats,
) -> ResultMessage {
    let uuid = MessageId::new_random();
    let mut result = ResultMessage::new(
        uuid,
        session_id,
        outcome.terminal_reason.clone(),
        outcome.text.clone(),
    )
    // A reason this version cannot pair (never produced by the runtime) degrades to the
    // failure result rather than a panic.
    .unwrap_or_else(|_| turn_failure_result(uuid, session_id, false, &outcome.text));
    result.stop_reason = outcome.stop_reason.clone();
    result.api_error_status = outcome.api_error_status.filter(|s| *s >= 400);
    result.duration_ms = u64::try_from(stats.duration.as_millis()).unwrap_or(u64::MAX);
    result.duration_api_ms = u64::try_from(stats.duration_api.as_millis()).unwrap_or(u64::MAX);
    result.num_turns = stats.num_turns;
    result.usage = stats.usage;
    result.model_usage = stats.model_usage.clone();
    result.total_cost_usd = stats.total_cost_usd;
    result.user_message_uuids = stats.user_message_uuids.clone();
    result.permission_denials = stats.permission_denials.clone();
    result
}

#[cfg(test)]
mod tests {
    use oxigent_protocol::ResultSubtype;

    use super::*;

    fn outcome(reason: Option<TerminalReason>, status: Option<u16>) -> TurnOutcome {
        TurnOutcome {
            terminal_reason: reason,
            text: "t".into(),
            stop_reason: Some(StopReason::EndTurn),
            api_error_status: status,
        }
    }

    #[test]
    fn result_pairs_subtype_and_error_flag_with_the_terminal_reason() {
        let session = SessionId::new_random();
        let stats = TurnStats::default();
        let cases = [
            (
                Some(TerminalReason::Completed),
                ResultSubtype::Success,
                false,
            ),
            (Some(TerminalReason::ApiError), ResultSubtype::Success, true),
            (
                Some(TerminalReason::MaxTurns),
                ResultSubtype::ErrorMaxTurns,
                true,
            ),
            (
                Some(TerminalReason::BudgetExhausted),
                ResultSubtype::ErrorMaxBudgetUsd,
                true,
            ),
            (
                Some(TerminalReason::TurnSetupFailed),
                ResultSubtype::ErrorDuringExecution,
                true,
            ),
            (None, ResultSubtype::ErrorDuringExecution, true),
        ];
        for (reason, subtype, is_error) in cases {
            let result = build_result(session, &outcome(reason.clone(), None), &stats);
            assert_eq!(
                (result.subtype, result.is_error),
                (subtype, is_error),
                "{reason:?}"
            );
            assert_eq!(result.terminal_reason, reason);
        }
    }

    #[test]
    fn result_carries_the_outcome_fields() {
        let mut stats = TurnStats {
            duration: Duration::from_millis(1500),
            duration_api: Duration::from_millis(900),
            num_turns: 2,
            total_cost_usd: 0.25,
            user_message_uuids: vec![MessageId::new_random()],
            ..TurnStats::default()
        };
        stats.usage.output_tokens = 42;
        let result = build_result(
            SessionId::new_random(),
            &outcome(Some(TerminalReason::ApiError), Some(529)),
            &stats,
        );
        assert_eq!(
            (result.duration_ms, result.duration_api_ms, result.num_turns),
            (1500, 900, 2)
        );
        assert_eq!(result.usage.output_tokens, 42);
        assert_eq!(result.total_cost_usd, 0.25);
        assert_eq!(result.api_error_status, Some(529));
        assert_eq!(result.user_message_uuids, stats.user_message_uuids);
        let redirect = build_result(
            SessionId::new_random(),
            &outcome(Some(TerminalReason::ApiError), Some(307)),
            &stats,
        );
        assert_eq!(
            redirect.api_error_status, None,
            "no status below 400 (C001-REQ-0225)"
        );
    }

    #[test]
    fn result_with_an_unpairable_reason_degrades_to_a_failure_result() {
        let result = build_result(
            SessionId::new_random(),
            &outcome(Some(TerminalReason::Other("future".into())), None),
            &TurnStats::default(),
        );
        assert_eq!(result.subtype, ResultSubtype::ErrorDuringExecution);
    }
}
