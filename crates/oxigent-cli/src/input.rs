//! The line reader of a line-based conversation (C001-T-084; C001-IF-004 "Terminal input",
//! C001-ADR-010): one reader owns standard input and hands over complete lines.
//!
//! - **Linux and macOS:** a background thread reads lines as they are entered; a line entered
//!   while a turn runs waits in the reader's queue, in entry order, until the conversation asks
//!   for the next line (the type-ahead queue, C001-REQ-1243).
//! - **Windows:** the reader thread starts a read only when the conversation asks for a line, so
//!   no cooked console read is pending while a turn runs; a line typed during the turn stays in
//!   the console input buffer and is read after the turn has ended (C001-T-100, Q-specrev-01).

use std::io::BufRead;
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

/// The line reader on this process's standard input.
pub struct LineReader {
    lines: mpsc::UnboundedReceiver<Input>,
    /// Windows: asks the reader thread for one line.
    #[cfg(windows)]
    want: std::sync::mpsc::Sender<()>,
    /// Windows: a request is out and its line has not been received yet.
    #[cfg(windows)]
    asked: bool,
    /// The end of input has been received; every later call returns it again.
    ended: bool,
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
    /// Starts the reader thread on standard input. The thread is detached: the process may exit
    /// while it waits for input.
    pub fn stdin() -> Self {
        let (tx, lines) = mpsc::unbounded_channel();
        #[cfg(windows)]
        let (want, asked) = std::sync::mpsc::channel::<()>();
        let _ = thread::Builder::new()
            .name("oxigent-stdin".to_owned())
            .spawn(move || {
                let stdin = std::io::stdin();
                let mut input = stdin.lock();
                loop {
                    #[cfg(windows)]
                    if asked.recv().is_err() {
                        return;
                    }
                    let item = read_line(&mut input);
                    let end = item.is_none();
                    if tx.send(item.map_or(Input::End, Input::Line)).is_err() || end {
                        return;
                    }
                }
            });
        Self {
            lines,
            #[cfg(windows)]
            want,
            #[cfg(windows)]
            asked: false,
            ended: false,
        }
    }
}

impl Lines for LineReader {
    async fn next(&mut self) -> Input {
        if self.ended {
            return Input::End;
        }
        #[cfg(windows)]
        if !self.asked {
            self.asked = self.want.send(()).is_ok();
        }
        let item = self.lines.recv().await.unwrap_or(Input::End);
        #[cfg(windows)]
        {
            self.asked = false;
        }
        self.ended = item == Input::End;
        item
    }
}
