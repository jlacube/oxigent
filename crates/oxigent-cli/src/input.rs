//! The line reader of a line-based conversation (C001-T-084; C001-IF-004 "Terminal input",
//! C001-ADR-010): one reader owns standard input and hands over complete lines.
//!
//! - **Read ahead** (Linux and macOS; on Windows a standard input that is no console, such as a
//!   pipe from Git Bash's mintty, 10-spec Round 56): a background thread reads lines as they are
//!   entered; a line entered while a turn runs waits in the reader's queue, in entry order, until
//!   the conversation asks for the next line (the type-ahead queue, C001-REQ-1243).
//! - **On request** (a Windows console): the reader thread reads a line only when the
//!   conversation asks for one, so nothing reads the console while a turn runs; a line typed
//!   during the turn stays in the console input buffer and is read after the turn has ended
//!   (C001-T-100, Q-specrev-01). The line is built from key events (C001-T-139, D-052).
//!
//! Before every prompt the queue hook ([`Prompts::discard`]) discards the queued lines and the
//! terminal's pending input; the prompt then takes its answer through the answer read
//! ([`Prompts::answer`]), so the answer never enters the type-ahead queue and is never sent as
//! a message (C001-REQ-1245).

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::thread;

use tokio::sync::mpsc;

/// What the reader hands over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    /// One complete line, without its line end.
    Line(String),
    /// End of input (Ctrl+D on Unix, Ctrl+Z and Enter on Windows) or a read error.
    End,
}

/// The source of the conversation's lines; tests inject their own.
pub(crate) trait Lines {
    /// The next line, or the end of input. Cancel-safe: a line is never lost when the future is
    /// dropped before it completes.
    async fn next(&mut self) -> Input;
}

/// What a prompt (the approval prompt, the trust question) needs from the reader while a turn
/// runs; tests inject their own.
pub(crate) trait Prompts {
    /// The queue hook: discards the lines waiting in the reader's queue and the terminal's
    /// pending input; returns the number of discarded lines (ERR-CLI-009).
    fn discard(&mut self) -> usize;
    /// The answer read: the next entered line, taken outside the type-ahead queue. Cancel-safe.
    /// `Send`, as the permission handler's future is.
    fn answer(&mut self) -> impl Future<Output = Input> + Send;
}

/// The discard the queue hook hands the queued lines to: the terminal's discard of C001-T-083.
type Discard = Box<dyn FnMut(&mut VecDeque<String>) -> usize + Send>;

/// When the reader thread reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// As lines arrive, into the type-ahead queue.
    ReadAhead,
    /// One line per request of the conversation (a Windows console).
    OnRequest,
}

/// The line reader on this process's standard input.
pub struct LineReader {
    lines: mpsc::UnboundedReceiver<Input>,
    /// When the reader thread reads.
    mode: Mode,
    /// On request: asks the reader thread for one line.
    want: std::sync::mpsc::Sender<()>,
    /// On request: a request is out and its line has not been received yet.
    asked: bool,
    /// The end of input has been received; every later call returns it again.
    ended: bool,
    /// The queue hook's discard.
    discard: Discard,
}

/// Reads one line from `input`: `None` at the end of input or on a read error.
fn read_line(input: &mut impl BufRead) -> Option<String> {
    let mut line = String::new();
    match input.read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim_end_matches(['\n', '\r']).to_owned()),
    }
}

impl LineReader {
    /// Starts the reader thread on standard input, with the terminal's discard of C001-T-083.
    /// The thread is detached: the process may exit while it waits for input.
    pub fn stdin() -> Self {
        // Windows console: lines built from key events, read on request (C001-T-139, D-052).
        #[cfg(windows)]
        if let Some(console) = crate::terminal::console_lines() {
            return Self::new(
                console,
                crate::terminal::discard_pending_input,
                Mode::OnRequest,
            );
        }
        Self::new(
            std::io::stdin(),
            crate::terminal::discard_pending_input,
            Mode::ReadAhead,
        )
    }

    /// Starts the reader thread on `source` in `mode`; the queue hook hands the queued lines to
    /// `discard`, which returns the number of discarded lines.
    pub(crate) fn new(
        source: impl Read + Send + 'static,
        discard: impl FnMut(&mut VecDeque<String>) -> usize + Send + 'static,
        mode: Mode,
    ) -> Self {
        let (tx, lines) = mpsc::unbounded_channel();
        let (want, asked) = std::sync::mpsc::channel::<()>();
        let _ = thread::Builder::new()
            .name("oxigent-stdin".to_owned())
            .spawn(move || {
                let mut input = BufReader::new(source);
                loop {
                    if mode == Mode::OnRequest && asked.recv().is_err() {
                        return;
                    }
                    crate::terminal::diag_pending(true);
                    let item = read_line(&mut input);
                    crate::terminal::diag_pending(false);
                    let end = item.is_none();
                    if tx.send(item.map_or(Input::End, Input::Line)).is_err() || end {
                        return;
                    }
                }
            });
        Self {
            lines,
            mode,
            want,
            asked: false,
            ended: false,
            discard: Box::new(discard),
        }
    }

    /// The next item of the reader: on request, asks the reader thread for exactly one line.
    async fn read(&mut self) -> Input {
        if self.ended {
            return Input::End;
        }
        if self.mode == Mode::OnRequest && !self.asked {
            crate::terminal::diag_console_mode("before read");
            self.asked = self.want.send(()).is_ok();
        }
        let item = self.lines.recv().await.unwrap_or(Input::End);
        self.asked = false;
        self.ended = item == Input::End;
        item
    }
}

impl Lines for LineReader {
    async fn next(&mut self) -> Input {
        self.read().await
    }
}

impl Prompts for LineReader {
    fn discard(&mut self) -> usize {
        // Read ahead: the lines the background reader has read during the turn. On request
        // (Windows console): none, as no read was pending; the typed-ahead lines are still in
        // the console buffer, which the discard drains.
        let mut queued = VecDeque::new();
        if !self.ended {
            while let Ok(item) = self.lines.try_recv() {
                match item {
                    Input::Line(line) => queued.push_back(line),
                    Input::End => {
                        self.ended = true;
                        break;
                    }
                }
            }
        }
        (self.discard)(&mut queued)
    }

    async fn answer(&mut self) -> Input {
        self.read().await
    }
}

/// Step 3 on the reader (C001-T-084; C001-REQ-1245; Q-t084step3-01): the reader runs on an
/// injected line source (a keyboard stand-in that hands over one entered line per read) and an
/// injected drain (the terminal's pending input: on Windows the console input buffer, counting
/// its lines; on Unix `tcflush`, counting none).
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use std::collections::VecDeque;
    use std::io::{self, Read};
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::{Duration, Instant};

    use super::*;

    #[derive(Default)]
    struct Pending {
        lines: VecDeque<String>,
        closed: bool,
        reads: usize,
    }

    /// The keyboard: lines the test enters, handed over one per read; a read waits for a line.
    #[derive(Clone, Default)]
    struct Keyboard(Arc<(Mutex<Pending>, Condvar)>);

    impl Keyboard {
        fn enter(&self, line: &str) {
            let (pending, changed) = &*self.0;
            pending.lock().unwrap().lines.push_back(format!("{line}\n"));
            changed.notify_all();
        }

        fn close(&self) {
            let (pending, changed) = &*self.0;
            pending.lock().unwrap().closed = true;
            changed.notify_all();
        }

        /// Entered lines no read has taken yet.
        fn unread(&self) -> usize {
            self.0.0.lock().unwrap().lines.len()
        }

        /// The reads the reader has started.
        #[cfg_attr(unix, allow(dead_code, reason = "the Windows expectations use it"))]
        fn reads(&self) -> usize {
            self.0.0.lock().unwrap().reads
        }

        /// Removes the unread lines and returns their count.
        fn take_unread(&self) -> usize {
            let mut pending = self.0.0.lock().unwrap();
            let count = pending.lines.len();
            pending.lines.clear();
            count
        }

        /// Waits until the reader has started its `n`-th read.
        #[cfg_attr(windows, allow(dead_code, reason = "the Unix expectations use it"))]
        fn wait_reads(&self, n: usize) {
            let (pending, changed) = &*self.0;
            let deadline = Instant::now() + Duration::from_secs(10);
            let mut guard = pending.lock().unwrap();
            while guard.reads < n {
                let left = deadline.saturating_duration_since(Instant::now());
                assert!(!left.is_zero(), "the reader started {} reads", guard.reads);
                guard = changed.wait_timeout(guard, left).unwrap().0;
            }
        }
    }

    impl Read for Keyboard {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let (pending, changed) = &*self.0;
            let mut guard = pending.lock().unwrap();
            guard.reads += 1;
            changed.notify_all();
            loop {
                if let Some(line) = guard.lines.pop_front() {
                    buf[..line.len()].copy_from_slice(line.as_bytes());
                    return Ok(line.len());
                }
                if guard.closed {
                    return Ok(0);
                }
                guard = changed.wait(guard).unwrap();
            }
        }
    }

    /// A reader on `keyboard` whose drain is the platform's: on Windows the unread lines are
    /// removed and counted (the console input buffer); on Unix they are removed and not
    /// counted (`tcflush`).
    fn reader(keyboard: &Keyboard) -> LineReader {
        let terminal = keyboard.clone();
        let mode = if cfg!(windows) {
            Mode::OnRequest
        } else {
            Mode::ReadAhead
        };
        LineReader::new(
            keyboard.clone(),
            move |queue| {
                crate::terminal::discard_with(queue, || {
                    let removed = terminal.take_unread();
                    Ok(if cfg!(windows) { removed } else { 0 })
                })
            },
            mode,
        )
    }

    /// A standard input that is no console, on every platform (on Windows, a pipe from Git
    /// Bash's mintty; 10-spec Round 56, CR-146): the reader reads ahead, and a line entered
    /// during a turn waits in the queue until the prompt's discard drops it with its count
    /// (C001-REQ-1244); the console drain fails there and counts nothing.
    #[test]
    fn read_ahead_on_a_pipe_a_line_entered_during_a_turn_is_discarded_at_the_prompt() {
        let keyboard = Keyboard::default();
        let mut lines = LineReader::new(
            keyboard.clone(),
            |queue| {
                crate::terminal::discard_with(queue, || {
                    Err(io::Error::other("no console on a pipe"))
                })
            },
            Mode::ReadAhead,
        );
        keyboard.enter("typed during the turn");
        // Started its second read: the line is in the reader's queue, not in the pipe.
        keyboard.wait_reads(2);
        assert_eq!(keyboard.unread(), 0);

        assert_eq!(lines.discard(), 1, "the queued line counts for ERR-CLI-009");
        keyboard.enter("y");
        assert_eq!(block_on(lines.answer()), Input::Line("y".to_owned()));
        keyboard.close();
        assert_eq!(block_on(lines.next()), Input::End);
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(future)
    }

    /// Two lines entered while a turn runs (the reader asked for no line): Unix, the
    /// background reader has read both into its queue; Windows, both stay unread.
    fn enter_during_turn(keyboard: &Keyboard) {
        keyboard.enter("typed one");
        keyboard.enter("typed two");
        #[cfg(unix)]
        {
            // Started its third read: both lines are in the reader's queue.
            keyboard.wait_reads(3);
            assert_eq!(keyboard.unread(), 0);
        }
        #[cfg(windows)]
        {
            assert_eq!(keyboard.reads(), 0, "no read started during the turn");
            assert_eq!(keyboard.unread(), 2);
        }
    }

    #[test]
    fn queue_hook_lines_entered_during_a_turn_are_discarded_with_their_count() {
        let keyboard = Keyboard::default();
        let mut lines = reader(&keyboard);
        enter_during_turn(&keyboard);

        assert_eq!(lines.discard(), 2);
        assert_eq!(keyboard.unread(), 0);

        keyboard.enter("after the prompt");
        assert_eq!(
            block_on(lines.next()),
            Input::Line("after the prompt".to_owned()),
            "a discarded line is never handed to the conversation"
        );
        keyboard.close();
        assert_eq!(block_on(lines.next()), Input::End);
    }

    #[test]
    fn queue_hook_with_nothing_entered_discards_nothing() {
        let keyboard = Keyboard::default();
        let mut lines = reader(&keyboard);
        #[cfg(unix)]
        keyboard.wait_reads(1);

        assert_eq!(lines.discard(), 0);
        keyboard.enter("next");
        assert_eq!(block_on(lines.next()), Input::Line("next".to_owned()));
        keyboard.close();
    }

    #[test]
    fn queue_hook_keeps_the_end_of_input() {
        let keyboard = Keyboard::default();
        let mut lines = reader(&keyboard);
        keyboard.enter("typed");
        keyboard.close();
        #[cfg(unix)]
        // Started its second read, which returned the end: both are in the reader's queue.
        keyboard.wait_reads(2);

        assert_eq!(lines.discard(), 1);
        assert_eq!(block_on(lines.answer()), Input::End);
        assert_eq!(block_on(lines.next()), Input::End);
    }

    #[test]
    fn answer_bypass_the_answer_read_returns_the_next_entered_line() {
        let keyboard = Keyboard::default();
        let mut lines = reader(&keyboard);
        enter_during_turn(&keyboard);
        assert_eq!(lines.discard(), 2);

        keyboard.enter("y");
        assert_eq!(block_on(lines.answer()), Input::Line("y".to_owned()));
        keyboard.enter("next");
        assert_eq!(
            block_on(lines.next()),
            Input::Line("next".to_owned()),
            "the answer is not returned by the following next call"
        );
        keyboard.close();
    }

    /// Windows: the answer read asks the reader thread for exactly one line, so no cooked read
    /// stays pending after the prompt; a line entered after the answer stays unread until the
    /// conversation asks for it.
    #[cfg(windows)]
    #[test]
    fn answer_bypass_on_windows_reads_exactly_one_line() {
        let keyboard = Keyboard::default();
        let mut lines = reader(&keyboard);
        assert_eq!(lines.discard(), 0);

        keyboard.enter("y");
        assert_eq!(block_on(lines.answer()), Input::Line("y".to_owned()));
        keyboard.enter("next");
        assert_eq!(keyboard.reads(), 1, "one read for the answer");
        assert_eq!(keyboard.unread(), 1, "no read pending after the prompt");

        assert_eq!(block_on(lines.next()), Input::Line("next".to_owned()));
        assert_eq!(keyboard.reads(), 2);
        keyboard.close();
    }

    /// Unix: the background reader keeps running after the answer read, so a line entered
    /// after the answer is read into the queue at once.
    #[cfg(unix)]
    #[test]
    fn answer_bypass_on_unix_the_background_reader_keeps_running() {
        let keyboard = Keyboard::default();
        let mut lines = reader(&keyboard);
        keyboard.wait_reads(1);
        assert_eq!(lines.discard(), 0);

        keyboard.enter("y");
        assert_eq!(block_on(lines.answer()), Input::Line("y".to_owned()));
        keyboard.enter("next");
        keyboard.wait_reads(3);
        assert_eq!(
            keyboard.unread(),
            0,
            "read into the queue without a request"
        );

        assert_eq!(block_on(lines.next()), Input::Line("next".to_owned()));
        keyboard.close();
    }
}
