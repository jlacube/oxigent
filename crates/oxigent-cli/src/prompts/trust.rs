//! The trust handler (C001-T-086; C001-IF-004 "Trust handler"; C001-REQ-1218 to C001-REQ-1220).
//! With a terminal on standard input and standard error it shows the folder path and the
//! sensitive keys found, escaped, then asks `Trust this folder? [y/N]:` and reads one line: `y`
//! trusts and remembers, anything else, end of input included, does not trust. Without a terminal
//! it does not trust. "Do not trust" is never recorded, so the next run asks again.

use std::io::Write;
use std::sync::Arc;

use oxigent::{TrustAnswer, TrustRequest};

use super::PromptIo;
use crate::escape::StderrText;
use crate::input::{Input, Prompts};

/// The trust question: the folder, the sensitive keys and the question.
pub(crate) fn question(request: &TrustRequest) -> StderrText {
    let mut text = StderrText::fixed("Folder: ");
    text.push_value(&request.directory.display().to_string());
    text.push_fixed("\nSensitive settings keys: ");
    for (i, key) in request.sensitive_keys.iter().enumerate() {
        if i > 0 {
            text.push_fixed(", ");
        }
        text.push_value(key);
    }
    text.push_fixed("\nTrust this folder? [y/N]:");
    text
}

/// Decides `request`: with `io` (a terminal on standard input and standard error) through the
/// trust question, without it "do not trust".
pub(crate) async fn decide<R: Prompts + Send, W: Write + Send>(
    io: Option<&PromptIo<R, W>>,
    request: &TrustRequest,
) -> TrustAnswer {
    let Some(io) = io else {
        return TrustAnswer::DoNotTrust;
    };
    match io.ask(&question(request)).await {
        Input::Line(line) if line.trim() == "y" => TrustAnswer::TrustAndRemember,
        Input::Line(_) | Input::End => TrustAnswer::DoNotTrust,
    }
}

/// The handler on the app's prompts; `io` is `None` without a terminal.
pub(crate) fn handler<R, W>(io: Option<Arc<PromptIo<R, W>>>) -> impl oxigent::TrustHandler
where
    R: Prompts + Send + 'static,
    W: Write + Send + 'static,
{
    move |request: TrustRequest| {
        let io = io.clone();
        async move { Ok(decide(io.as_deref(), &request).await) }
    }
}

/// Checks of the trust question that drive the handler (C001-T-086). On Windows (D-044, D-045;
/// C001-DOD-037): the trust-prompt part of check (5) of the note under C001-TS-1332, and the
/// Windows escaping check of the note under C001-TS-1321 for the folder path of C001-TS-1303. On
/// Linux and macOS: C001-TS-1328 (`@unix`). Each case is a fresh run: a fresh handler, writer
/// capture and control tracker, the terminal check of standard error injected as a terminal, and
/// an answer source that ends without a line, so no run waits on the console.
#[cfg(test)]
mod handler_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)
    #![cfg_attr(not(windows), allow(dead_code, unused_imports))] // helpers of the Windows checks

    use std::sync::Mutex;

    use super::*;
    use crate::args::OutputFormat;
    use crate::conversation::SharedLines;
    use crate::output::control_tracker::ControlTracker;
    use crate::terminal::{ModeQuery, RESTORE, StderrState};

    /// The reader: `discarded` typed-ahead lines in its queue, then the end of input.
    struct Reader {
        discarded: usize,
    }

    impl Prompts for Reader {
        fn discard(&mut self) -> usize {
            std::mem::take(&mut self.discarded)
        }
        async fn answer(&mut self) -> Input {
            Input::End
        }
    }

    /// A writer capture shared with the prompt.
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

    /// One fresh run: `before` written through the app's standard-output path as a result in the
    /// `text` format (nothing when `None`), then the handler decides `request` with `discarded`
    /// lines in the queue. Returns the answer and the captured standard error.
    fn run(
        before: Option<&str>,
        discarded: usize,
        request: &TrustRequest,
    ) -> (TrustAnswer, String) {
        let mut tracker = ControlTracker::default();
        if let Some(text) = before {
            let message = crate::test_support::result(text);
            if let Some(rendered) = crate::output::render(OutputFormat::Text, &message) {
                crate::emit(&rendered, &mut tracker, &mut Vec::new());
            }
        }
        let capture = Capture::default();
        let state = StderrState {
            is_terminal: true,
            mode: ModeQuery::VirtualTerminal,
        };
        let io = PromptIo::new(
            SharedLines::new(Reader { discarded }),
            capture.clone(),
            state,
            tracker,
        );
        let answer = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(decide(Some(&io), request));
        let err = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
        (answer, err)
    }

    fn repo() -> TrustRequest {
        TrustRequest::new(r"C:\home\repo", vec!["env".to_owned()])
    }

    const NOTICE: &str = "warning: discarded 1 line(s) typed during the turn\n";

    #[test]
    fn the_question_names_the_folder_and_the_keys() {
        let request = TrustRequest::new(
            "/home/u/repo",
            vec!["env".to_owned(), "permissions.allow".to_owned()],
        );
        assert_eq!(
            question(&request).as_str(),
            "Folder: /home/u/repo\nSensitive settings keys: env, permissions.allow\n\
             Trust this folder? [y/N]:"
        );
    }

    #[test]
    fn end_of_input_does_not_trust() {
        assert_eq!(run(None, 0, &repo()).0, TrustAnswer::DoNotTrust);
    }

    #[test]
    fn without_a_terminal_the_handler_does_not_trust() {
        let answer = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(decide::<Reader, Capture>(None, &repo()));
        assert_eq!(answer, TrustAnswer::DoNotTrust);
    }

    #[cfg(windows)]
    #[test]
    fn win_restore_check_5_before_a_trust_prompt() {
        let (_, err) = run(Some("A\u{1b}[8mB"), 0, &repo());
        assert!(err.starts_with(&format!("{RESTORE}Folder: ")), "{err:?}");
        assert_eq!(err.matches(RESTORE).count(), 1, "{err:?}");
    }

    #[cfg(windows)]
    #[test]
    fn win_restore_check_5_before_a_trust_prompt_with_the_notice() {
        let (_, err) = run(Some("A\u{1b}[8mB"), 1, &repo());
        assert!(
            err.starts_with(&format!("{RESTORE}{NOTICE}Folder: ")),
            "{err:?}"
        );
        assert_eq!(err.matches(RESTORE).count(), 1, "{err:?}");
    }

    #[cfg(windows)]
    #[test]
    fn win_restore_check_5_before_a_trust_prompt_plain() {
        for discarded in [0, 1] {
            let (_, err) = run(Some("Plain."), discarded, &repo());
            assert!(!err.contains(RESTORE), "{discarded}: {err:?}");
            let expected = if discarded == 1 { NOTICE } else { "" };
            assert!(
                err.starts_with(&format!("{expected}Folder: ")),
                "{discarded}: {err:?}"
            );
        }
    }

    /// The folder path of C001-TS-1303: "<home>/repo", U+202E, "txt.gpj".
    #[cfg(windows)]
    #[test]
    fn win_escape_the_folder_path_in_the_trust_question() {
        let request = TrustRequest::new("C:\\home\\repo\u{202e}txt.gpj", vec!["env".to_owned()]);
        let (_, err) = run(None, 0, &request);
        assert!(err.contains("repo\\u{202e}txt.gpj"), "{err:?}");
        let raw: Vec<char> = err
            .chars()
            .filter(|&c| c != '\n' && crate::escape::is_escaped_char(c))
            .collect();
        assert!(raw.is_empty(), "{raw:?}: {err:?}");
        assert!(!err.contains(RESTORE), "{err:?}");
    }

    /// C001-TS-1328 (`@unix`, D-044): standard output has received "A", U+000E and "B"; the
    /// writer capture stands for the captured pseudo-terminal, whose output processing only adds
    /// U+000D before each line feed.
    #[cfg(unix)]
    #[test]
    fn handler_ts_1328_the_restore_sequence_comes_before_the_trust_question() {
        let request = TrustRequest::new("/home/u/repo", vec!["env".to_owned()]);
        let (_, err) = run(Some("A\u{e}B"), 0, &request);
        let restore = err.find(RESTORE).unwrap_or_else(|| panic!("{err:?}"));
        let folder = err.find("/home/u/repo").unwrap();
        let ask = err.find("Trust this folder? [y/N]:").unwrap();
        assert!(restore < folder && folder < ask, "{err:?}");
    }
}
