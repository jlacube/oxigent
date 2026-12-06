//! Exit codes of the app (C001-T-087; C001-IF-004 "Exit codes", C001-REQ-1230, C001-REQ-1231)
//! and the exit write point of a single-turn run.

use std::io::Write;
use std::process::ExitCode;

use crate::escape::StderrText;
use crate::output::control_tracker::ControlTracker;
use crate::{run, signals, terminal};

/// Success.
pub const SUCCESS: u8 = 0;

/// A failed run: the result's `is_error` is true (`<F>` of the CAP-12 conventions).
pub const FAILED_RUN: u8 = 1;

/// A usage error, before any model request (ERR-CLI-001, ERR-CLI-002, ERR-CLI-005).
pub const USAGE_ERROR: u8 = 2;

/// An SDK error before or during a run (ERR-CLI-003), and piped input above 10 MiB.
pub const SDK_ERROR: u8 = 3;

/// A single-turn run interrupted with Ctrl+C (C001-REQ-1239).
pub const INTERRUPTED: u8 = 130;

/// A termination signal (C001-REQ-1234).
pub const TERMINATED: u8 = 143;

/// `error: <Display text> (<code>)` of an SDK error (ERR-CLI-003), the text escaped.
pub fn sdk_error(error: &oxigent::Error) -> StderrText {
    let mut text = StderrText::fixed("error: ");
    text.push_value(&error.to_string());
    text.push_fixed(" (");
    text.push_fixed(error.code());
    text.push_fixed(")\n");
    text
}

/// The exit write point of a single-turn run: the outcome's standard-error lines, then, before
/// the app exits whatever its exit code, the restore sequence once standard output has received
/// a control character, while standard error interprets control sequences (C001-IF-004
/// "Terminal state", item 3; C001-REQ-1248).
pub fn finish(
    outcome: Result<run::Turn, oxigent::Error>,
    tracker: &ControlTracker,
    state: terminal::StderrState,
    err: &mut impl Write,
) -> ExitCode {
    let code = exit_of(outcome, err);
    let _ = terminal::write_restore(tracker.armed(), state, err);
    code
}

/// The exit status of a run's outcome, with its standard-error lines: the report of an error
/// result (ERR-CLI-006, C001-REQ-1232), the line of a run without a result, or the SDK error.
fn exit_of(outcome: Result<run::Turn, oxigent::Error>, err: &mut impl Write) -> ExitCode {
    let turn = match outcome {
        Ok(turn) => turn,
        Err(error) => {
            crate::write_err_to(err, &sdk_error(&error));
            return ExitCode::from(SDK_ERROR);
        }
    };
    if let Some(result) = turn.result.as_ref().filter(|r| r.is_error) {
        let message = oxigent::Message::Result(result.clone());
        crate::write_err_to(err, &crate::conversation::error_report(&message));
    }
    // A termination exits 143 and an interrupt 130, whatever the result.
    match (turn.signal, turn.result) {
        (Some(signals::Signal::Termination), _) => ExitCode::from(TERMINATED),
        (Some(signals::Signal::Interrupt), _) => ExitCode::from(INTERRUPTED),
        (None, Some(result)) if result.is_error => ExitCode::from(FAILED_RUN),
        (None, Some(_)) => ExitCode::from(SUCCESS),
        (None, None) => {
            crate::write_err_to(
                err,
                &StderrText::fixed("error: the run ended without a result\n"),
            );
            ExitCode::from(FAILED_RUN)
        }
    }
}

/// Windows check (5) of the note under C001-TS-1332 before exit with `<F>` and with status 3
/// (C001-T-087; D-044, D-045, Q-restorewindows-01; C001-DOD-037): a fresh run per exit status,
/// the result text written first through the app's standard-output path, with the terminal check
/// of standard error and the console-mode query result injected and standard error captured.
#[cfg(all(test, windows))]
mod win_restore_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use super::*;
    use crate::args::OutputFormat;
    use crate::terminal::{ModeQuery, RESTORE, StderrState};
    use crate::test_support::{error_result, result};

    /// One run: `text` written through the standard-output path as a result in the `text`
    /// format, then the exit write point with `outcome`. Returns the exit status and the restore
    /// count of standard error.
    fn run(text: &str, outcome: Result<run::Turn, oxigent::Error>) -> (ExitCode, usize) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut tracker = ControlTracker::default();
        if let Some(rendered) = crate::output::render(OutputFormat::Text, &result(text)) {
            crate::emit(&rendered, &mut tracker, &mut out);
        }
        let state = StderrState {
            is_terminal: true,
            mode: ModeQuery::VirtualTerminal,
        };
        let code = finish(outcome, &tracker, state, &mut err);
        let err = String::from_utf8(err).unwrap();
        (code, err.matches(RESTORE).count())
    }

    fn failed() -> Result<run::Turn, oxigent::Error> {
        let oxigent::Message::Result(result) = error_result("overloaded") else {
            panic!("a result message");
        };
        Ok(run::Turn {
            result: Some(result),
            signal: None,
        })
    }

    #[test]
    fn win_restore_check_5_before_exit_with_the_failed_run_status() {
        assert_eq!(
            run("A\u{1b}[8mB", failed()),
            (ExitCode::from(FAILED_RUN), 1)
        );
    }

    #[test]
    fn win_restore_check_5_before_exit_with_the_failed_run_status_plain() {
        assert_eq!(run("Plain.", failed()), (ExitCode::from(FAILED_RUN), 0));
    }

    #[test]
    fn win_restore_check_5_before_exit_with_status_3() {
        assert_eq!(
            run("A\u{1b}[8mB", Err(oxigent::Error::MissingCredential)),
            (ExitCode::from(SDK_ERROR), 1)
        );
    }

    #[test]
    fn win_restore_check_5_before_exit_with_status_3_plain() {
        assert_eq!(
            run("Plain.", Err(oxigent::Error::MissingCredential)),
            (ExitCode::from(SDK_ERROR), 0)
        );
    }
}
