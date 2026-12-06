//! The signals of the app (C001-T-088; C001-IF-004 "Signals", "Exit codes"; C001-ADR-011):
//! the interrupt (SIGINT on Linux and macOS, Ctrl+C on Windows) and the termination (SIGTERM on
//! Linux and macOS, Ctrl+Break on Windows). Once installed, neither ends the process by default.
//!
//! - Interrupt while a turn runs: `Client::interrupt`; a single-turn run then exits 130, a
//!   line-based conversation waits for the next line (C001-REQ-1239, C001-REQ-1240). At the input
//!   prompt of a line-based conversation: close and exit 0 (C001-REQ-1211).
//! - Termination: cancel the running query, then exit 143 (C001-REQ-1234), the restore sequence
//!   written first when armed (C001-IF-004 "Terminal state", item 3).
//!
//! A Windows process started with Ctrl+C ignored keeps that setting: the app never calls
//! `SetConsoleCtrlHandler` (no safe wrapper, C001-CON-16), so Ctrl+C does not reach it and
//! Ctrl+Break still ends the run (C001-ADR-011 rule 8; accepted residual risk, C001-RISK-028).

/// A signal the app handles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// SIGINT, Ctrl+C.
    Interrupt,
    /// SIGTERM, Ctrl+Break.
    Termination,
}

/// The source of the signals; tests inject their own.
pub(crate) trait SignalSource {
    /// Completes at the next signal. Cancel-safe.
    async fn next(&mut self) -> Signal;
}

/// The signals of this process.
pub struct Signals {
    #[cfg(unix)]
    interrupt: Option<tokio::signal::unix::Signal>,
    #[cfg(unix)]
    termination: Option<tokio::signal::unix::Signal>,
    #[cfg(windows)]
    interrupt: Option<tokio::signal::windows::CtrlC>,
    #[cfg(windows)]
    termination: Option<tokio::signal::windows::CtrlBreak>,
}

impl Signals {
    /// Installs the handlers; a handler that cannot be installed never reports its signal.
    pub fn install() -> Self {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};
            Self {
                interrupt: signal(SignalKind::interrupt()).ok(),
                termination: signal(SignalKind::terminate()).ok(),
            }
        }
        #[cfg(windows)]
        {
            use tokio::signal::windows::{ctrl_break, ctrl_c};
            Self {
                interrupt: ctrl_c().ok(),
                termination: ctrl_break().ok(),
            }
        }
    }
}

/// The next value of an optional signal stream; never completes without one.
macro_rules! next_of {
    ($signal:expr) => {
        async {
            match &mut $signal {
                Some(signal) => {
                    if signal.recv().await.is_none() {
                        std::future::pending::<()>().await;
                    }
                }
                None => std::future::pending::<()>().await,
            }
        }
    };
}

impl SignalSource for Signals {
    async fn next(&mut self) -> Signal {
        tokio::select! {
            biased;
            () = next_of!(self.termination) => Signal::Termination,
            () = next_of!(self.interrupt) => Signal::Interrupt,
        }
    }
}

/// The 130 and 143 parts of check (5) of the note under C001-TS-1332 (C001-T-088; D-044,
/// Q-restorewindows-01; C001-DOD-037): fresh runs of the app's standard-output path and its exit
/// write point for a single-turn run interrupted with Ctrl+C (130) and a termination (143), with
/// the terminal check of standard error and the console-mode query result injected and standard
/// error captured. No console control event is delivered.
#[cfg(all(test, windows))]
mod win_restore_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use std::process::ExitCode;

    use super::Signal;
    use crate::args::OutputFormat;
    use crate::output::{self, control_tracker::ControlTracker};
    use crate::run::Turn;
    use crate::terminal::{ModeQuery, RESTORE, StderrState};
    use crate::test_support::result;

    /// One run whose result text is `text`, ended by `signal`: the exit status and the restore
    /// count of standard error.
    fn run(text: &str, signal: Signal) -> (ExitCode, usize) {
        let message = result(text);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut tracker = ControlTracker::default();
        if let Some(rendered) = output::render(OutputFormat::Text, &message) {
            crate::emit(&rendered, &mut tracker, &mut out);
        }
        let oxigent::Message::Result(result) = message else {
            panic!("a result message");
        };
        let turn = Turn {
            result: Some(result),
            signal: Some(signal),
        };
        let state = StderrState {
            is_terminal: true,
            mode: ModeQuery::VirtualTerminal,
        };
        let code = crate::finish(Ok(turn), &tracker, state, &mut err);
        let err = String::from_utf8(err).unwrap();
        (code, err.matches(RESTORE).count())
    }

    #[test]
    fn win_restore_check_5_before_exit_with_status_130() {
        assert_eq!(
            run("A\u{1b}[8mB", Signal::Interrupt),
            (ExitCode::from(130), 1)
        );
    }

    #[test]
    fn win_restore_check_5_before_exit_with_status_130_plain() {
        assert_eq!(run("Plain.", Signal::Interrupt), (ExitCode::from(130), 0));
    }

    #[test]
    fn win_restore_check_5_before_exit_with_status_143() {
        assert_eq!(
            run("A\u{1b}[8mB", Signal::Termination),
            (ExitCode::from(143), 1)
        );
    }

    #[test]
    fn win_restore_check_5_before_exit_with_status_143_plain() {
        assert_eq!(run("Plain.", Signal::Termination), (ExitCode::from(143), 0));
    }
}
