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
use oxigent::{Client, Error, Message, MessageStream, Options, SessionId};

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
    /// The session's ID, as `Client::session_id` gives it (C001-T-144).
    fn session_id(&self) -> SessionId;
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
            return failed(session, e).await;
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
                    Some(Err(e)) => return failed(session, e).await,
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
                            return failed(session, e).await;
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

/// The `End::Failed` paths (C001-T-144; critic CR-91): the session is closed before the end, as
/// at the other ends (step 1 of C001-IF-004 "Order at the end").
async fn failed(session: &mut impl Session, error: Error) -> End {
    session.close().await;
    End::Failed(error)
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

/// What the end routine knows of the conversation's session (C001-T-144).
pub(crate) struct Ending<'a> {
    /// The ID of `Client::session_id`.
    pub id: SessionId,
    /// Whether the run continued or resumed the session (`-c`, `-r`).
    pub resumed: bool,
    /// The options the conversation was started with.
    pub options: &'a Options,
}

/// The end of a line-based conversation (C001-T-144; C001-IF-004 "Session line", "Order at the
/// end"): the `error:` line of an SDK error, then for a new session the read-back check, then the
/// restore sequence when due, then `session <id>` as the last line. Returns the exit status.
pub(crate) async fn end_conversation<E: Write>(
    end: End,
    ending: &Ending<'_>,
    armed: bool,
    state: StderrState,
    err: &mut E,
) -> u8 {
    let code = match &end {
        End::Closed => 0,
        End::Failed(error) => {
            crate::write_err_to(err, &crate::exit::sdk_error(error));
            crate::exit::SDK_ERROR
        }
        End::NoResult => {
            crate::write_err_to(
                err,
                &StderrText::fixed("error: the run ended without a result\n"),
            );
            crate::exit::FAILED_RUN
        }
        End::Terminated => crate::exit::TERMINATED,
    };
    // The five ends of C001-REQ-1268; a stream that ended without a result is none of them.
    let end_due = !matches!(end, End::NoResult);
    // Step 2: for a new session, the read-back check, after the close or cancel of step 1. Any
    // error means no line and nothing else (Q-cliexitid-03).
    let line = end_due
        && (ending.resumed
            || oxigent::recent_exchanges(ending.options, &ending.id, 0)
                .await
                .is_ok());
    // Step 3: the restore sequence when due; step 4: the session line, the last line.
    let _ = terminal::write_restore(armed, state, err);
    if line {
        let mut text = StderrText::fixed("session ");
        text.push_value(&ending.id.to_string());
        text.push_fixed("\n");
        crate::write_err_to(err, &text);
    }
    code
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

    fn cancel(&self) {
        self.client.cancel();
    }

    async fn close(&mut self) {
        // A failure to close changes nothing the user sees.
        let _ = self.client.close().await;
    }

    fn session_id(&self) -> SessionId {
        self.client.session_id()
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
        fn session_id(&self) -> SessionId {
            SessionId::new_random()
        }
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
        fn session_id(&self) -> SessionId {
            SessionId::new_random()
        }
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

/// The end of a conversation (C001-T-144): C001-TS-1383 as `conversation_end_` tests on the
/// three platforms (C001-TC-122), and the Windows check of C001-TS-1374 as
/// `win_restore_session_line_` tests (C001-DOD-038). The session is a double; the read-back check
/// calls the real `recent_exchanges` on a storage directory the test writes with the transcript
/// helper of the resume-display capture tests (C001-T-143).
#[cfg(test)]
mod end_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, Ordering};

    use tokio::sync::mpsc;

    use super::*;
    use crate::resume::tests::{Store, exchanges, prompt, reply};
    use crate::terminal::ModeQuery;

    /// One input step of a run. `End` and `Signal` serve the Windows checks only.
    #[derive(Clone, Copy)]
    #[cfg_attr(not(windows), allow(dead_code))]
    enum Step {
        Line(&'static str),
        /// End of input (Ctrl+D).
        End,
        /// A signal at the input prompt; no further input comes.
        Signal(Signal),
    }

    /// The input lines of a run; a signal step goes to the signal source.
    struct Script {
        steps: VecDeque<Step>,
        signals: mpsc::UnboundedSender<Signal>,
    }

    impl Lines for Script {
        async fn next(&mut self) -> Input {
            match self.steps.pop_front() {
                Some(Step::Line(l)) => Input::Line(l.to_owned()),
                Some(Step::End) | None => Input::End,
                Some(Step::Signal(s)) => {
                    self.signals.send(s).unwrap();
                    std::future::pending().await
                }
            }
        }
    }

    /// Signals delivered by the script or the session.
    struct Channel(mpsc::UnboundedReceiver<Signal>);

    impl SignalSource for Channel {
        async fn next(&mut self) -> Signal {
            match self.0.recv().await {
                Some(signal) => signal,
                None => std::future::pending().await,
            }
        }
    }

    /// The session double: "Hello" returns Ok and ends its turn with the success result `text`;
    /// "More" returns ERR-SES-003 (`fail_more`) or starts a turn whose answer is held while the
    /// double delivers a termination (C001-TS-1372, last row).
    struct Double {
        id: SessionId,
        text: &'static str,
        fail_more: bool,
        pending: VecDeque<Message>,
        signals: mpsc::UnboundedSender<Signal>,
        cancelled: AtomicBool,
        closed: bool,
    }

    impl Session for Double {
        async fn send(&mut self, line: String) -> Result<(), Error> {
            if line == "More" {
                if self.fail_more {
                    return Err(Error::SessionClosed);
                }
                self.signals.send(Signal::Termination).unwrap();
                return Ok(());
            }
            self.pending
                .push_back(crate::test_support::result(self.text));
            Ok(())
        }
        async fn next_message(&mut self) -> Option<Result<Message, Error>> {
            if let Some(message) = self.pending.pop_front() {
                return Some(Ok(message));
            }
            if self.cancelled.load(Ordering::SeqCst) {
                return None;
            }
            std::future::pending().await
        }
        fn interrupt(&self) {}
        fn cancel(&self) {
            self.cancelled.store(true, Ordering::SeqCst);
        }
        async fn close(&mut self) {
            self.closed = true;
        }
        fn session_id(&self) -> SessionId {
            self.id
        }
    }

    /// One run: the conversation code, then its end routine. Returns the status, standard error
    /// and whether the session was closed.
    fn run(
        steps: &[Step],
        fail_more: bool,
        id: SessionId,
        resumed: bool,
        store: &Store,
        text: &'static str,
        state: StderrState,
    ) -> (u8, String, bool) {
        let (tx, rx) = mpsc::unbounded_channel();
        let mut lines = Script {
            steps: steps.iter().copied().collect(),
            signals: tx.clone(),
        };
        let mut session = Double {
            id,
            text,
            fail_more,
            pending: VecDeque::new(),
            signals: tx,
            cancelled: AtomicBool::new(false),
            closed: false,
        };
        let options = store.options();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut tracker = ControlTracker::default();
        let code = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let mut w = Writers {
                    format: OutputFormat::Text,
                    out: &mut out,
                    err: &mut err,
                    state,
                    tracker: &mut tracker,
                };
                let end = converse(&mut session, &mut lines, &mut Channel(rx), None, &mut w).await;
                let ending = Ending {
                    id: session.session_id(),
                    resumed,
                    options: &options,
                };
                end_conversation(end, &ending, tracker.armed(), state, &mut err).await
            });
        (code, String::from_utf8(err).unwrap(), session.closed)
    }

    const PLAIN: StderrState = StderrState {
        is_terminal: false,
        mode: ModeQuery::Unix,
    };

    /// C001-TS-1383: "Hello", then "More", whose send fails with ERR-SES-003.
    fn ts_1383(
        resumed: bool,
        write: impl FnOnce(&Store, SessionId),
    ) -> (SessionId, u8, String, bool) {
        let store = Store::new();
        let id = SessionId::new_random();
        write(&store, id);
        let (code, err, closed) = run(
            &[Step::Line("Hello"), Step::Line("More")],
            true,
            id,
            resumed,
            &store,
            "OK",
            PLAIN,
        );
        (id, code, err, closed)
    }

    fn assert_error_line(err: &str) {
        assert!(
            err.lines()
                .any(|l| l == "error: the session is closed (ERR-SES-003)"),
            "{err:?}"
        );
    }

    #[test]
    fn conversation_end_ts_1383_row_1_the_session_was_resumed() {
        let (id, code, err, closed) = ts_1383(true, |s, id| {
            s.write(id, &exchanges(id, 1));
        });
        assert_eq!(code, 3);
        assert_error_line(&err);
        assert_eq!(
            err.lines().last(),
            Some(format!("session {id}").as_str()),
            "{err:?}"
        );
        assert!(err.ends_with('\n'));
        assert!(closed, "the End::Failed path closes the session");
    }

    #[test]
    fn conversation_end_ts_1383_row_2_a_new_session_has_a_transcript() {
        let (id, code, err, closed) = ts_1383(false, |s, id| {
            s.write(id, &[prompt(id, "Hello"), reply(id, "OK")]);
        });
        assert_eq!(code, 3);
        assert_error_line(&err);
        assert_eq!(
            err.lines().last(),
            Some(format!("session {id}").as_str()),
            "{err:?}"
        );
        assert!(closed);
    }

    #[test]
    fn conversation_end_ts_1383_row_3_a_new_session_has_no_transcript() {
        let (_, code, err, closed) = ts_1383(false, |_, _| {});
        assert_eq!(code, 3);
        assert_error_line(&err);
        assert!(!err.lines().any(|l| l.starts_with("session ")), "{err:?}");
        assert_eq!(
            err.lines().last(),
            Some("error: the session is closed (ERR-SES-003)"),
            "{err:?}"
        );
        assert!(closed);
    }

    /// The five ends of C001-TS-1372, after the turn of "Hello"; and their exit statuses.
    #[cfg(windows)]
    const ENDS: [(&str, &[Step], u8); 5] = [
        ("exit", &[Step::Line("Hello"), Step::Line("exit")], 0),
        ("end of input", &[Step::Line("Hello"), Step::End], 0),
        (
            "interrupt at the prompt",
            &[Step::Line("Hello"), Step::Signal(Signal::Interrupt)],
            0,
        ),
        (
            "termination at the prompt",
            &[Step::Line("Hello"), Step::Signal(Signal::Termination)],
            143,
        ),
        (
            "termination while a turn runs",
            &[Step::Line("Hello"), Step::Line("More")],
            143,
        ),
    ];

    /// The Windows check of C001-TS-1374 for result `text`: a fresh run per end, standard error
    /// a capture, its terminal check and the console-mode query injected (VT processing on).
    #[cfg(windows)]
    fn win_check(text: &'static str, restore_due: bool) {
        use crate::terminal::RESTORE;
        let mut failed = Vec::new();
        for (name, steps, status) in ENDS {
            let store = Store::new();
            let id = SessionId::new_random();
            store.write(id, &[prompt(id, "Hello"), reply(id, text)]);
            let state = StderrState {
                is_terminal: true,
                mode: ModeQuery::VirtualTerminal,
            };
            let (code, err, _) = run(steps, false, id, false, &store, text, state);
            let line = format!("session {id}\n");
            let tail = if restore_due {
                format!("{RESTORE}{line}")
            } else {
                line.clone()
            };
            let ok = code == status
                && err.ends_with(&tail)
                && err.matches(&line).count() == 1
                && (restore_due || !err.contains(RESTORE));
            if !ok {
                failed.push(format!("{name}: exit {code}, expected {status}: {err:?}"));
            }
        }
        assert!(failed.is_empty(), "{text:?}:\n{}", failed.join("\n"));
    }

    #[cfg(windows)]
    #[test]
    fn win_restore_session_line_after_the_restore_sequence_at_the_five_ends() {
        win_check("A\u{1b}[8mB", true);
    }

    #[cfg(windows)]
    #[test]
    fn win_restore_session_line_without_a_restore_sequence_at_the_five_ends_plain() {
        win_check("Plain.", false);
    }
}
