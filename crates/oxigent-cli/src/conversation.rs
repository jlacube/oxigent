//! The line-based conversation (C001-T-084; C001-IF-004 "Commands", "Terminal input",
//! "Signals"): one session on a [`Client`], each non-blank line entered at the input prompt the
//! next user message, lines entered while a turn runs sent as later turns in entry order.
//!
//! - Start without a prompt argument, or after the prompt argument with `--interactive`
//!   (C001-REQ-1209, C001-REQ-1210).
//! - End of input, a line holding only the word `exit`, or an interrupt at the input prompt
//!   closes the session (C001-REQ-1211); a blank line is ignored (C001-REQ-1212).
//! - An error result is reported on standard error and the session stays open (C001-REQ-1213).
//! - An interrupt while a turn runs interrupts that turn; the conversation then waits for the
//!   next line (C001-IF-004 "Signals").
//! - Each return to the input prompt writes the restore sequence once standard output has
//!   received a control character (C001-IF-004 "Terminal state", item 2; C001-REQ-1248).

use std::io::Write;

use futures_util::StreamExt;
use oxigent::{Client, Error, Message, MessageStream, Options};

use crate::args::OutputFormat;
use crate::escape::StderrText;
use crate::input::{Input, Lines};
use crate::output::{self, control_tracker::ControlTracker};
use crate::terminal::{self, StderrState};

/// The session a conversation runs on; tests inject their own.
pub(crate) trait Session {
    /// Starts a turn with `line` as its user message.
    async fn send(&mut self, line: String) -> Result<(), Error>;
    /// The next message of the session's stream; `None` once the stream has ended.
    async fn next_message(&mut self) -> Option<Result<Message, Error>>;
    /// Interrupts the running turn without waiting for it to end.
    fn interrupt(&self);
    /// Closes the session.
    async fn close(&mut self);
}

/// The interrupt signal (SIGINT, Ctrl+C); tests inject their own.
pub(crate) trait Interrupts {
    /// Completes at the next interrupt. Cancel-safe.
    async fn next(&mut self);
}

/// How a conversation ended.
#[derive(Debug)]
pub(crate) enum End {
    /// End of input, `exit` or an interrupt at the input prompt: exit status 0.
    Closed,
    /// An SDK error in the session: exit status 3.
    Failed(Error),
    /// The stream ended while a turn ran, without its result.
    NoResult,
}

/// Where a conversation writes, and what decides the restore sequence.
pub(crate) struct Writers<'a, O: Write, E: Write> {
    /// The output format of standard output.
    pub format: OutputFormat,
    /// Standard output, through the control-character tracker.
    pub out: &'a mut O,
    /// Standard error.
    pub err: &'a mut E,
    /// The terminal check and console mode of standard error.
    pub state: StderrState,
    /// Whether standard output has received a tracked control character.
    pub tracker: &'a mut ControlTracker,
}

/// The ERR-CLI-006 report of a turn result whose `is_error` is true (C001-IF-004 "Output";
/// C001-REQ-1213): `error: <terminal_reason>`, or `error: <subtype>` without a terminal reason,
/// then each entry of `errors` (error subtype) or each line of `result` (subtype `success`) on
/// its own line, indented by two spaces. Every value is escaped.
pub fn error_report(message: &Message) -> StderrText {
    let json = message.to_json();
    let mut text = StderrText::fixed("error: ");
    let name = json["terminal_reason"]
        .as_str()
        .or_else(|| json["subtype"].as_str())
        .unwrap_or_default();
    text.push_value(name);
    text.push_fixed("\n");
    let lines: Vec<String> = if json["subtype"] == "success" {
        json["result"]
            .as_str()
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    } else {
        json["errors"]
            .as_array()
            .map(|all| {
                all.iter()
                    .filter_map(|e| e.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    for line in lines {
        text.push_fixed("  ");
        text.push_value(&line);
        text.push_fixed("\n");
    }
    text
}

/// Runs the conversation: `first` (the prompt argument with `--interactive`) as the first turn,
/// then one turn per non-blank line of `lines`, until the conversation ends. Lines that `lines`
/// holds while a turn runs are handled after it, in entry order (C001-REQ-1243).
pub(crate) async fn converse<O: Write, E: Write>(
    session: &mut impl Session,
    lines: &mut impl Lines,
    interrupts: &mut impl Interrupts,
    first: Option<String>,
    w: &mut Writers<'_, O, E>,
) -> End {
    let mut running = false;
    if let Some(prompt) = first {
        if let Err(e) = session.send(prompt).await {
            return End::Failed(e);
        }
        running = true;
    }
    loop {
        if running {
            tokio::select! {
                biased;
                item = session.next_message() => match item {
                    Some(Ok(message)) => {
                        if let Some(text) = output::render(w.format, &message) {
                            crate::emit(&text, w.tracker, w.out);
                        }
                        if let Message::Result(result) = &message {
                            if result.is_error {
                                crate::write_err_to(w.err, &error_report(&message));
                            }
                            running = false;
                            // Back at the input prompt (item 2 of "Terminal state").
                            let _ = terminal::write_restore(w.tracker.armed(), w.state, w.err);
                        }
                    }
                    Some(Err(e)) => return End::Failed(e),
                    None => return End::NoResult,
                },
                () = interrupts.next() => session.interrupt(),
            }
        } else {
            tokio::select! {
                biased;
                () = interrupts.next() => break,
                input = lines.next() => match input {
                    Input::End => break,
                    Input::Line(line) => {
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        if trimmed == "exit" {
                            break;
                        }
                        if let Err(e) = session.send(line).await {
                            return End::Failed(e);
                        }
                        running = true;
                    }
                },
            }
        }
    }
    session.close().await;
    End::Closed
}

/// The session on a [`Client`] and its message stream.
pub struct ClientSession {
    client: Client,
    stream: MessageStream,
}

impl ClientSession {
    /// Opens the session.
    ///
    /// # Errors
    ///
    /// The start checks of `Client::connect`.
    pub async fn connect(options: Options) -> Result<Self, Error> {
        let (client, stream) = Client::connect(options).await?;
        Ok(Self { client, stream })
    }
}

impl Session for ClientSession {
    async fn send(&mut self, line: String) -> Result<(), Error> {
        self.client.send(line).await.map(|_| ())
    }

    async fn next_message(&mut self) -> Option<Result<Message, Error>> {
        self.stream.next().await
    }

    fn interrupt(&self) {
        // The interrupted turn still yields its result through the stream, read meanwhile.
        let client = self.client.clone();
        tokio::spawn(async move {
            let _ = client.interrupt().await;
        });
    }

    async fn close(&mut self) {
        // A failure to close changes nothing the user sees.
        let _ = self.client.close().await;
    }
}

/// The interrupt signal of this process: SIGINT on Linux and macOS, Ctrl+C on Windows. Once
/// installed, an interrupt no longer ends the process by default.
pub struct Signals {
    #[cfg(unix)]
    signal: Option<tokio::signal::unix::Signal>,
    #[cfg(windows)]
    signal: Option<tokio::signal::windows::CtrlC>,
}

impl Signals {
    /// Installs the handler; without one (installation failed) no interrupt is ever reported.
    pub fn install() -> Self {
        #[cfg(unix)]
        let signal = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt()).ok();
        #[cfg(windows)]
        let signal = tokio::signal::windows::ctrl_c().ok();
        Self { signal }
    }
}

impl Interrupts for Signals {
    async fn next(&mut self) {
        match &mut self.signal {
            Some(signal) => {
                if signal.recv().await.is_none() {
                    std::future::pending::<()>().await;
                }
            }
            None => std::future::pending::<()>().await,
        }
    }
}

/// The input-prompt part of check (5) of the note under C001-TS-1332 (C001-T-084; D-044,
/// Q-restorewindows-01; C001-DOD-037): fresh runs of the conversation loop with the terminal
/// check of standard error and the console-mode query result injected, standard error captured,
/// and the lines and results coming from injected sources, never the console.
#[cfg(all(test, windows))]
mod win_restore_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::io;
    use std::rc::Rc;

    use super::*;
    use crate::terminal::{ModeQuery, RESTORE};

    /// Standard error captured in a buffer shared with the line source.
    #[derive(Clone, Default)]
    struct Capture(Rc<RefCell<Vec<u8>>>);

    impl Capture {
        fn restores(&self) -> usize {
            String::from_utf8(self.0.borrow().clone())
                .unwrap()
                .matches(RESTORE)
                .count()
        }
    }

    impl Write for Capture {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// The lines of a run; records how many restore sequences standard error holds each time
    /// the loop reads the next line (that is, at the input prompt).
    struct Script {
        lines: VecDeque<&'static str>,
        err: Capture,
        seen: Vec<usize>,
    }

    impl Lines for Script {
        async fn next(&mut self) -> Input {
            self.seen.push(self.err.restores());
            self.lines
                .pop_front()
                .map_or(Input::End, |l| Input::Line(l.to_owned()))
        }
    }

    /// One result per sent line, in order.
    struct Results {
        texts: VecDeque<&'static str>,
        pending: VecDeque<Message>,
    }

    impl Session for Results {
        async fn send(&mut self, _line: String) -> Result<(), Error> {
            let text = self.texts.pop_front().unwrap();
            self.pending
                .push_back(crate::win_restore_tests::result(text));
            Ok(())
        }
        async fn next_message(&mut self) -> Option<Result<Message, Error>> {
            self.pending.pop_front().map(Ok)
        }
        fn interrupt(&self) {}
        async fn close(&mut self) {}
    }

    struct Never;

    impl Interrupts for Never {
        async fn next(&mut self) {
            std::future::pending::<()>().await;
        }
    }

    /// Enters "First" and "Second" at the input prompt, the results being `texts`, then ends the
    /// input. Returns the restore counts at each read of a line, and standard output.
    fn run(texts: [&'static str; 2]) -> (Vec<usize>, String) {
        let err = Capture::default();
        let mut lines = Script {
            lines: VecDeque::from(["First", "Second"]),
            err: err.clone(),
            seen: Vec::new(),
        };
        let mut session = Results {
            texts: VecDeque::from(texts),
            pending: VecDeque::new(),
        };
        let (mut out, mut err_writer) = (Vec::new(), err.clone());
        let mut tracker = ControlTracker::default();
        let mut w = Writers {
            format: OutputFormat::Text,
            out: &mut out,
            err: &mut err_writer,
            state: StderrState {
                is_terminal: true,
                mode: ModeQuery::VirtualTerminal,
            },
            tracker: &mut tracker,
        };
        let end = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(converse(&mut session, &mut lines, &mut Never, None, &mut w));
        assert!(matches!(end, End::Closed), "{end:?}");
        (lines.seen, String::from_utf8(out).unwrap())
    }

    #[test]
    fn win_restore_check_5_at_each_return_to_the_input_prompt() {
        let (seen, out) = run(["A\u{1b}[8mB", "A\u{1b}[8mB"]);
        assert_eq!(out, "A\u{1b}[8mB\nA\u{1b}[8mB\n");
        // Before the first line none; once more at each later return to the input prompt.
        assert_eq!(seen, [0, 1, 2]);
    }

    #[test]
    fn win_restore_check_5_at_each_return_to_the_input_prompt_plain() {
        let (seen, out) = run(["Plain.", "Plain."]);
        assert_eq!(out, "Plain.\nPlain.\n");
        assert_eq!(seen, [0, 0, 0], "no restore sequence");
    }
}
