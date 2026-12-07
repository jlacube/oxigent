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
//! - The prompt handlers reach the reader through [`SharedLines`] while a turn runs: the queue
//!   hook before the prompt, then the answer read (C001-REQ-1245).

use std::io::Write;
use std::sync::Arc;

use futures_util::StreamExt;
use oxigent::{Client, Error, Message, MessageStream, Options};

use crate::args::OutputFormat;
use crate::escape::StderrText;
use crate::input::{Input, Lines, Prompts};
use crate::output::{self, control_tracker::ControlTracker};
use crate::signals::{Signal, SignalSource};
use crate::terminal::{self, StderrState};

/// The session a conversation runs on; tests inject their own.
pub(crate) trait Session {
    /// Starts a turn with `line` as its user message.
    async fn send(&mut self, line: String) -> Result<(), Error>;
    /// The next message of the session's stream; `None` once the stream has ended.
    async fn next_message(&mut self) -> Option<Result<Message, Error>>;
    /// Interrupts the running turn without waiting for it to end.
    fn interrupt(&self);
    /// Cancels the session: the running query stops and the stream ends (C001-REQ-1234).
    fn cancel(&self);
    /// Closes the session.
    async fn close(&mut self);
}

/// The reader shared by the conversation loop and the prompt handlers (C001-T-084 step 3).
/// The loop reads lines through it only at the input prompt; the prompt preamble of C001-T-085
/// and the trust prompt of C001-T-086 call [`SharedLines::discard`] and
/// [`SharedLines::answer`] while a turn runs, when the loop does not hold it.
pub(crate) struct SharedLines<R>(Arc<tokio::sync::Mutex<R>>);

impl<R> Clone for SharedLines<R> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<R: Prompts> SharedLines<R> {
    /// Shares `reader`.
    pub(crate) fn new(reader: R) -> Self {
        Self(Arc::new(tokio::sync::Mutex::new(reader)))
    }

    /// The queue hook: discards the queued lines and the terminal's pending input before a
    /// prompt; returns their number for the ERR-CLI-009 notice.
    pub(crate) async fn discard(&self) -> usize {
        self.0.lock().await.discard()
    }

    /// The answer read: the prompt's answer, which never enters the type-ahead queue.
    pub(crate) async fn answer(&self) -> Input {
        self.0.lock().await.answer().await
    }
}

impl<R: Lines> Lines for SharedLines<R> {
    async fn next(&mut self) -> Input {
        self.0.lock().await.next().await
    }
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
    /// A termination signal: the session was cancelled; exit status 143.
    Terminated,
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
    signals: &mut impl SignalSource,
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
                        if let Some(notice) = crate::diagnostics::notice(&message) {
                            crate::write_err_to(w.err, &notice);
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
                signal = signals.next() => match signal {
                    Signal::Interrupt => session.interrupt(),
                    Signal::Termination => return terminate(session, w).await,
                },
            }
        } else {
            tokio::select! {
                biased;
                signal = signals.next() => match signal {
                    Signal::Interrupt => break,
                    Signal::Termination => return terminate(session, w).await,
                },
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

/// The termination path (C001-REQ-1234): cancels the session, writes the messages it still
/// delivers, and ends once its stream has ended.
async fn terminate<O: Write, E: Write>(
    session: &mut impl Session,
    w: &mut Writers<'_, O, E>,
) -> End {
    session.cancel();
    while let Some(Ok(message)) = session.next_message().await {
        if let Some(text) = output::render(w.format, &message) {
            crate::emit(&text, w.tracker, w.out);
        }
    }
    End::Terminated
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

    /// The session's ID (the resume display, C001-T-143).
    pub fn session_id(&self) -> oxigent::SessionId {
        self.client.session_id()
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

    fn cancel(&self) {
        self.client.cancel();
    }

    async fn close(&mut self) {
        // A failure to close changes nothing the user sees.
        let _ = self.client.close().await;
    }
}

/// Step 3 in the loop (C001-T-084; C001-REQ-1245; Q-t084step3-01): a prompt stand-in, called
/// by the session while a turn runs, uses the conversation's [`SharedLines`] handle like the
/// prompt preamble of C001-T-085 and the trust prompt of C001-T-086: the queue hook, then the
/// answer read.
#[cfg(test)]
mod step3_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use std::collections::VecDeque;
    use std::sync::Mutex;

    use super::*;
    use crate::input::Prompts;
    use crate::terminal::ModeQuery;

    /// Lines entered while a turn runs, shared by the keyboard and the session.
    type Typed = Arc<Mutex<VecDeque<String>>>;

    /// The lines: those entered while a turn runs wait in `typed` (the reader's queue); the
    /// others are entered later, at the input prompt or as a prompt's answer.
    struct Keyboard {
        typed: Typed,
        later: VecDeque<&'static str>,
    }

    impl Keyboard {
        fn take_later(&mut self) -> Input {
            self.later
                .pop_front()
                .map_or(Input::End, |l| Input::Line(l.to_owned()))
        }
    }

    impl Lines for Keyboard {
        async fn next(&mut self) -> Input {
            let typed = self.typed.lock().unwrap().pop_front();
            match typed {
                Some(line) => Input::Line(line),
                None => self.take_later(),
            }
        }
    }

    impl Prompts for Keyboard {
        fn discard(&mut self) -> usize {
            terminal::discard_with(&mut self.typed.lock().unwrap(), || Ok(0))
        }
        async fn answer(&mut self) -> Input {
            self.take_later()
        }
    }

    /// One result per sent line. During the first turn two lines are entered, then the prompt
    /// stand-in runs before the result arrives.
    struct Turns {
        sent: Vec<String>,
        pending: VecDeque<Message>,
        typed: Typed,
        lines: SharedLines<Keyboard>,
        prompted: Vec<(usize, Input)>,
    }

    impl Session for Turns {
        async fn send(&mut self, line: String) -> Result<(), Error> {
            if self.sent.is_empty() {
                self.typed
                    .lock()
                    .unwrap()
                    .extend(["typed one".to_owned(), "typed two".to_owned()]);
            }
            self.sent.push(line);
            self.pending.push_back(crate::test_support::result("Done."));
            Ok(())
        }
        async fn next_message(&mut self) -> Option<Result<Message, Error>> {
            if self.sent.len() == 1 && self.prompted.is_empty() {
                // The prompt stand-in: queue hook, then the answer read.
                let discarded = self.lines.discard().await;
                let answer = self.lines.answer().await;
                self.prompted.push((discarded, answer));
            }
            self.pending.pop_front().map(Ok)
        }
        fn interrupt(&self) {}
        fn cancel(&self) {}
        async fn close(&mut self) {}
    }

    struct Never;

    impl crate::signals::SignalSource for Never {
        async fn next(&mut self) -> crate::signals::Signal {
            std::future::pending().await
        }
    }

    /// Enters "first", answers the prompt of its turn with "y", enters "second", ends the
    /// input. Returns the session.
    fn run() -> Turns {
        let typed: Typed = Arc::default();
        let mut lines = SharedLines::new(Keyboard {
            typed: typed.clone(),
            later: VecDeque::from(["first", "y", "second"]),
        });
        let mut session = Turns {
            sent: Vec::new(),
            pending: VecDeque::new(),
            typed,
            lines: lines.clone(),
            prompted: Vec::new(),
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut tracker = ControlTracker::default();
        let mut w = Writers {
            format: OutputFormat::Text,
            out: &mut out,
            err: &mut err,
            state: StderrState {
                is_terminal: false,
                mode: ModeQuery::Unix,
            },
            tracker: &mut tracker,
        };
        let end = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(converse(&mut session, &mut lines, &mut Never, None, &mut w));
        assert!(matches!(end, End::Closed), "{end:?}");
        session
    }

    #[test]
    fn queue_hook_the_prompt_gets_the_count_and_the_session_never_the_discarded_lines() {
        let session = run();
        assert_eq!(session.prompted.len(), 1);
        assert_eq!(session.prompted[0].0, 2, "count of the discarded lines");
        assert!(
            !session.sent.iter().any(|l| l.starts_with("typed")),
            "{:?}",
            session.sent
        );
        assert_eq!(session.sent, ["first", "second"]);
    }

    #[test]
    fn answer_bypass_the_session_never_receives_the_prompt_answer() {
        let session = run();
        assert_eq!(session.prompted[0].1, Input::Line("y".to_owned()));
        assert!(!session.sent.iter().any(|l| l == "y"), "{:?}", session.sent);
        assert_eq!(session.sent, ["first", "second"]);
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
            self.pending.push_back(crate::test_support::result(text));
            Ok(())
        }
        async fn next_message(&mut self) -> Option<Result<Message, Error>> {
            self.pending.pop_front().map(Ok)
        }
        fn interrupt(&self) {}
        fn cancel(&self) {}
        async fn close(&mut self) {}
    }

    struct Never;

    impl crate::signals::SignalSource for Never {
        async fn next(&mut self) -> crate::signals::Signal {
            std::future::pending().await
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
