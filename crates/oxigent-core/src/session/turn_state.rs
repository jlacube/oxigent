//! Turn state machine (`40-domain/state-machines.md` §1; C001-T-019).
//!
//! The states and the allowed transitions of a turn. A transition the table does not allow is an
//! error value the session turns into an internal error result, never a panic (C001-CON-18).

use std::fmt;

/// A state of the turn lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TurnState {
    /// No turn runs.
    Idle,
    /// The turn is being prepared (budget check, settings reload).
    SettingUp,
    /// A model request is in flight.
    Requesting,
    /// Tool calls of the last response run.
    RunningTools,
    /// The history is being compacted.
    Compacting,
    /// The result message is being built.
    Ending,
    /// The turn was cancelled; no result follows.
    Cancelled,
}

/// What moves the turn on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TurnEvent {
    /// A user message was sent, or pending inputs remain at the end of a turn.
    Start,
    /// Setup finished; the first request goes out.
    SetupDone,
    /// Setup ended the turn (budget spent, setup failure).
    SetupEnded,
    /// The context size reached the compaction threshold.
    ThresholdReached,
    /// The request is resent (retry, `pause_turn`, refusal with fallback).
    Resend,
    /// The response asked for tools within the limits.
    ToolUse,
    /// The request's outcome ends the turn.
    RequestEnded,
    /// The window was exceeded or the prompt was too long.
    WindowExceeded,
    /// Every tool result is ready.
    ToolsDone,
    /// Interrupt, or a deny with interrupt.
    Interrupt,
    /// The summary was applied.
    SummaryApplied,
    /// The summary failed or the refill breaker tripped.
    CompactionEnded,
    /// The result message was emitted.
    ResultEmitted,
    /// Cancel, or the stream or `Client` was dropped.
    Cancel,
}

/// A transition the state machine does not allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForbiddenTransition {
    /// The state the turn was in.
    pub from: TurnState,
    /// The event that does not apply there.
    pub event: TurnEvent,
}

impl fmt::Display for ForbiddenTransition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "internal error: turn event {:?} is not allowed in state {:?}",
            self.event, self.from
        )
    }
}

impl std::error::Error for ForbiddenTransition {}

impl TurnState {
    /// The state after `event`.
    ///
    /// # Errors
    ///
    /// [`ForbiddenTransition`] when `event` does not apply in this state.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_core::session::turn_state::{TurnEvent, TurnState};
    ///
    /// let state = TurnState::Idle.next(TurnEvent::Start)?;
    /// assert_eq!(state, TurnState::SettingUp);
    /// assert!(TurnState::Idle.next(TurnEvent::ToolUse).is_err());
    /// # Ok::<(), oxigent_core::session::turn_state::ForbiddenTransition>(())
    /// ```
    pub fn next(self, event: TurnEvent) -> Result<Self, ForbiddenTransition> {
        use TurnEvent as E;
        use TurnState as S;
        let next = match (self, event) {
            (S::Idle, E::Start) => S::SettingUp,
            (S::SettingUp, E::SetupEnded) => S::Ending,
            (S::SettingUp, E::ThresholdReached) => S::Compacting,
            (S::SettingUp, E::SetupDone) => S::Requesting,
            (S::Requesting, E::Resend) => S::Requesting,
            (S::Requesting, E::ToolUse) => S::RunningTools,
            (S::Requesting, E::WindowExceeded) => S::Compacting,
            (S::Requesting, E::RequestEnded | E::Interrupt) => S::Ending,
            (S::RunningTools, E::ToolsDone) => S::Requesting,
            (S::RunningTools, E::ThresholdReached) => S::Compacting,
            (S::RunningTools, E::Interrupt) => S::Ending,
            (S::Compacting, E::SummaryApplied) => S::Requesting,
            (S::Compacting, E::CompactionEnded) => S::Ending,
            (S::Ending, E::ResultEmitted) => S::Idle,
            (S::SettingUp | S::Requesting | S::RunningTools | S::Compacting, E::Cancel) => {
                S::Cancelled
            }
            (from, event) => return Err(ForbiddenTransition { from, event }),
        };
        Ok(next)
    }

    /// Whether a turn is active (cancel applies).
    #[must_use]
    pub fn is_active(self) -> bool {
        matches!(
            self,
            Self::SettingUp | Self::Requesting | Self::RunningTools | Self::Compacting
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_STATES: [TurnState; 7] = [
        TurnState::Idle,
        TurnState::SettingUp,
        TurnState::Requesting,
        TurnState::RunningTools,
        TurnState::Compacting,
        TurnState::Ending,
        TurnState::Cancelled,
    ];

    const ALL_EVENTS: [TurnEvent; 14] = [
        TurnEvent::Start,
        TurnEvent::SetupDone,
        TurnEvent::SetupEnded,
        TurnEvent::ThresholdReached,
        TurnEvent::Resend,
        TurnEvent::ToolUse,
        TurnEvent::RequestEnded,
        TurnEvent::WindowExceeded,
        TurnEvent::ToolsDone,
        TurnEvent::Interrupt,
        TurnEvent::SummaryApplied,
        TurnEvent::CompactionEnded,
        TurnEvent::ResultEmitted,
        TurnEvent::Cancel,
    ];

    #[test]
    fn turn_state_allowed_transitions_of_the_diagram() {
        use TurnEvent as E;
        use TurnState as S;
        let allowed = [
            (S::Idle, E::Start, S::SettingUp),
            (S::SettingUp, E::SetupEnded, S::Ending),
            (S::SettingUp, E::ThresholdReached, S::Compacting),
            (S::SettingUp, E::SetupDone, S::Requesting),
            (S::Requesting, E::Resend, S::Requesting),
            (S::Requesting, E::ToolUse, S::RunningTools),
            (S::Requesting, E::WindowExceeded, S::Compacting),
            (S::Requesting, E::RequestEnded, S::Ending),
            (S::Requesting, E::Interrupt, S::Ending),
            (S::RunningTools, E::ToolsDone, S::Requesting),
            (S::RunningTools, E::ThresholdReached, S::Compacting),
            (S::RunningTools, E::Interrupt, S::Ending),
            (S::Compacting, E::SummaryApplied, S::Requesting),
            (S::Compacting, E::CompactionEnded, S::Ending),
            (S::Ending, E::ResultEmitted, S::Idle),
            (S::SettingUp, E::Cancel, S::Cancelled),
            (S::Requesting, E::Cancel, S::Cancelled),
            (S::RunningTools, E::Cancel, S::Cancelled),
            (S::Compacting, E::Cancel, S::Cancelled),
        ];
        for (from, event, to) in allowed {
            assert_eq!(from.next(event), Ok(to), "{from:?} --{event:?}-->");
        }
        // Every other pair is forbidden, without a panic.
        let mut forbidden = 0;
        for from in ALL_STATES {
            for event in ALL_EVENTS {
                if !allowed.iter().any(|(f, e, _)| *f == from && *e == event) {
                    let error = from.next(event).expect_err("forbidden");
                    assert_eq!(error, ForbiddenTransition { from, event });
                    assert!(error.to_string().starts_with("internal error"));
                    forbidden += 1;
                }
            }
        }
        assert_eq!(
            forbidden,
            ALL_STATES.len() * ALL_EVENTS.len() - allowed.len()
        );
    }

    #[test]
    fn turn_state_cancel_applies_only_to_active_states() {
        for state in ALL_STATES {
            assert_eq!(
                state.next(TurnEvent::Cancel).is_ok(),
                state.is_active(),
                "{state:?}"
            );
        }
    }
}
