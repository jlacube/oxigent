//! Warnings on standard error (C001-T-087; C001-REQ-1232, C001-IF-004 "Output"): the runtime's
//! diagnostics at level `Warning` and above, and the informational messages of the stream (for
//! example withheld keys, C001-REQ-0833), each as `warning: <text>` with the text escaped
//! (C001-REQ-1242).

use std::io::Write;
use std::sync::{Arc, Mutex};

use oxigent::{Diagnostic, DiagnosticLevel, DiagnosticSink, Message, SystemMessage};

use crate::escape::StderrText;

/// `warning: <text>` with `text` escaped.
fn warning(text: &str) -> StderrText {
    let mut line = StderrText::fixed("warning: ");
    line.push_value(text);
    line.push_fixed("\n");
    line
}

/// The diagnostics sink of a run: it writes each record at level `Warning` and above to `err`,
/// standard error or a test's capture.
pub struct Diagnostics<W> {
    err: Arc<Mutex<W>>,
}

impl<W> Diagnostics<W> {
    /// A sink writing to `err`.
    pub fn new(err: W) -> Self {
        Self {
            err: Arc::new(Mutex::new(err)),
        }
    }
}

impl<W: Write + Send + 'static> DiagnosticSink for Diagnostics<W> {
    fn record(&self, diagnostic: &Diagnostic) {
        if diagnostic.level > DiagnosticLevel::Warning {
            return;
        }
        let mut err = self.err.lock().unwrap_or_else(|e| e.into_inner());
        crate::write_err_to(&mut *err, &warning(&diagnostic.message));
    }
}

/// The `warning:` line of an informational message of the stream, `None` for other messages.
pub fn notice(message: &Message) -> Option<StderrText> {
    match message {
        Message::System(SystemMessage::Informational(info)) => Some(warning(&info.content)),
        _ => None,
    }
}

/// The Windows escaping check of the note under C001-TS-1321 for the inputs of C001-T-087
/// (D-045; C001-DOD-037): each a fresh run with a fresh sink, writer capture and control tracker,
/// the terminal check of standard error injected as a terminal, and nothing written through the
/// app's standard-output path before.
#[cfg(all(test, windows))]
mod win_escape_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use super::*;
    use crate::output::control_tracker::ControlTracker;
    use crate::terminal::{ModeQuery, RESTORE, StderrState};

    /// A writer capture shared with the sink.
    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<u8>>>);

    impl Write for Capture {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().write(buf)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Capture {
        fn text(&self) -> String {
            String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
        }
    }

    /// Raw characters of the escape form (C001-IF-004) other than the layout line feed.
    fn raw_escaped(text: &str) -> Vec<char> {
        text.chars()
            .filter(|&c| c != '\n' && crate::escape::is_escaped_char(c))
            .collect()
    }

    fn terminal() -> StderrState {
        StderrState {
            is_terminal: true,
            mode: ModeQuery::VirtualTerminal,
        }
    }

    /// The C001-TS-1320 key name in the ERR-DIAG-001 `warning:` line.
    #[test]
    fn win_escape_ts_1320_the_key_name_in_the_skipped_entry_warning() {
        let capture = Capture::default();
        let sink = Diagnostics::new(capture.clone());
        let tracker = ControlTracker::default();
        let mut record = Diagnostic::new(
            DiagnosticLevel::Warning,
            "C:\\repo\\.claude\\settings.json: skipped env.A\u{1b}[2J: not a string",
        );
        record.code = Some("settings.invalid_entry".to_owned());
        sink.record(&record);
        let mut err = Vec::new();
        let _ = crate::terminal::write_restore(tracker.armed(), terminal(), &mut err);
        let text = capture.text();
        assert!(text.starts_with("warning: "), "{text:?}");
        assert!(text.contains("A\\u{1b}[2J"), "{text:?}");
        assert!(raw_escaped(&text).is_empty(), "{text:?}");
        assert!(!text.contains(RESTORE) && err.is_empty(), "{text:?}");
    }

    /// The C001-TS-1321 API error message in the error report of the exit write point.
    #[test]
    fn win_escape_ts_1321_the_api_error_message_in_the_error_report() {
        let message = "API error 400 invalid_request_error: bad\u{1b}]0;x\u{7}input";
        let result = crate::test_support::error_result(message);
        let oxigent::Message::Result(result) = result else {
            panic!("a result message");
        };
        let tracker = ControlTracker::default();
        let mut err = Vec::new();
        let turn = crate::run::Turn {
            result: Some(result),
            signal: None,
        };
        let code = crate::exit::finish(Ok(turn), &tracker, terminal(), &mut err);
        let text = String::from_utf8(err).unwrap();
        assert_eq!(code, std::process::ExitCode::from(crate::exit::FAILED_RUN));
        assert!(text.starts_with("error: api_error\n  "), "{text:?}");
        assert!(text.contains("bad\\u{1b}]0;x\\u{7}input"), "{text:?}");
        assert!(raw_escaped(&text).is_empty(), "{text:?}");
        assert!(!text.contains(RESTORE), "{text:?}");
    }
}
