//! Pseudo-terminal backend of the CLI harness: `portable-pty` 0.9.0 on Linux, macOS and Windows
//! (system ConPTY), as C001-ADR-011 names it.
//!
//! Only the safe API of rule 2 is used: `native_pty_system().openpty`, `spawn_command`,
//! `take_writer`, `try_clone_reader`, `resize` and `Child::{try_wait, wait, process_id, kill}`.
//! The output collector answers the ConPTY cursor-position query `ESC[6n` with `ESC[1;1R`
//! (rule 4), otherwise the child's output stalls.

use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};

use super::harness::Exit;

/// A writer to the terminal input, shared with the collector that answers cursor queries.
pub type SharedWriter = Arc<Mutex<Box<dyn Write + Send>>>;

const CURSOR_QUERY: &[u8] = b"\x1b[6n";
const CURSOR_ANSWER: &[u8] = b"\x1b[1;1R";

/// Collects one output stream on a thread, so a child never blocks on a full pipe or terminal.
pub struct Collector {
    rx: Receiver<Vec<u8>>,
    bytes: Vec<u8>,
    /// End of the last match of [`Collector::wait_for`]; the next wait searches after it.
    cursor: usize,
    closed: bool,
}

impl Collector {
    /// Starts the reader thread. With `answer`, every cursor-position query in the stream is
    /// answered on that writer (C001-ADR-011 rule 4).
    pub fn spawn(mut reader: Box<dyn Read + Send>, answer: Option<SharedWriter>) -> Self {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            // The last bytes of the previous chunk, so a query split over two reads is seen.
            let mut tail: Vec<u8> = Vec::new();
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let chunk = buf[..n].to_vec();
                        if let Some(writer) = &answer {
                            let mut seen = tail.clone();
                            seen.extend_from_slice(&chunk);
                            let queries = seen
                                .windows(CURSOR_QUERY.len())
                                .filter(|w| *w == CURSOR_QUERY)
                                .count();
                            if queries > 0
                                && let Ok(mut w) = writer.lock()
                            {
                                for _ in 0..queries {
                                    let _ = w.write_all(CURSOR_ANSWER);
                                }
                                let _ = w.flush();
                            }
                            // Fewer bytes than a query: a complete query is never kept, so each
                            // one is answered once.
                            let keep = seen.len().min(CURSOR_QUERY.len() - 1);
                            tail = seen[seen.len() - keep..].to_vec();
                        }
                        if tx.send(chunk).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        Self {
            rx,
            bytes: Vec::new(),
            cursor: 0,
            closed: false,
        }
    }

    fn drain(&mut self) {
        while let Ok(chunk) = self.rx.try_recv() {
            self.bytes.extend_from_slice(&chunk);
        }
    }

    fn receive(&mut self, deadline: Instant) -> bool {
        let left = deadline.saturating_duration_since(Instant::now());
        match self.rx.recv_timeout(left) {
            Ok(chunk) => {
                self.bytes.extend_from_slice(&chunk);
                true
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => {
                self.closed = true;
                false
            }
        }
    }

    /// Waits until `marker` appears after the previous match and returns the time taken; the
    /// error carries the output received so far.
    pub fn wait_for(&mut self, marker: &str, timeout: Duration) -> Result<Duration, String> {
        self.wait_for_end(marker, timeout)
            .map(|(waited, _, _)| waited)
    }

    /// Like [`Collector::wait_for`], and returns the whole line that holds the marker, from the
    /// marker to the end of the line, once that line is complete.
    pub fn wait_for_line(&mut self, marker: &str, timeout: Duration) -> Result<String, String> {
        let started = Instant::now();
        let (_, start, end) = self.wait_for_end(marker, timeout)?;
        let deadline = started + timeout;
        loop {
            if let Some(nl) = self.bytes[end..].iter().position(|b| *b == b'\n') {
                let line = String::from_utf8_lossy(&self.bytes[start..end + nl]);
                self.cursor = end + nl;
                return Ok(line.trim_end_matches('\r').to_owned());
            }
            if self.closed {
                let line = String::from_utf8_lossy(&self.bytes[start..]).into_owned();
                return Ok(line.trim_end_matches('\r').to_owned());
            }
            if !self.receive(deadline) && Instant::now() >= deadline {
                return Err(format!(
                    "the line holding {marker:?} did not end within {timeout:?}; output so far:\n{}",
                    self.text()
                ));
            }
        }
    }

    fn wait_for_end(
        &mut self,
        marker: &str,
        timeout: Duration,
    ) -> Result<(Duration, usize, usize), String> {
        let started = Instant::now();
        let deadline = started + timeout;
        let needle = marker.as_bytes();
        loop {
            self.drain();
            if let Some(pos) = find(&self.bytes[self.cursor..], needle) {
                let start = self.cursor + pos;
                self.cursor = start + needle.len();
                return Ok((started.elapsed(), start, self.cursor));
            }
            if self.closed || Instant::now() >= deadline {
                let why = if self.closed {
                    "the stream ended"
                } else {
                    "timed out"
                };
                return Err(format!(
                    "{marker:?} not seen ({why} after {:?}); output so far:\n{}",
                    started.elapsed(),
                    self.text()
                ));
            }
            self.receive(deadline);
        }
    }

    /// Waits until the stream ends (the writer side closed); false after `timeout`.
    pub fn wait_closed(&mut self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        while !self.closed {
            if !self.receive(deadline) && Instant::now() >= deadline {
                break;
            }
        }
        self.drain();
        self.closed
    }

    /// Everything received so far, decoded lossily as UTF-8.
    pub fn text(&mut self) -> String {
        self.drain();
        String::from_utf8_lossy(&self.bytes).into_owned()
    }

    /// Whether the stream has ended (the writer side closed).
    pub fn is_closed(&mut self) -> bool {
        self.drain();
        self.closed
    }

    /// The collector's part of a hang report (C001-T-139): whether the stream ended, how many
    /// bytes arrived and where the last match ended, the output so far as escaped raw bytes, and
    /// as text with the terminal sequences (ConPTY's included) removed.
    pub fn hang_report(&mut self) -> String {
        self.drain();
        format!(
            "stream ended: {}; {} byte(s) received; last match ended at byte {}\n\
             --- raw (escaped) ---\n{}\n--- text, terminal sequences removed ---\n{}\n",
            self.closed,
            self.bytes.len(),
            self.cursor,
            self.bytes.escape_ascii(),
            strip_sequences(&String::from_utf8_lossy(&self.bytes))
        )
    }
}

/// `text` without terminal escape sequences: CSI (`ESC [ … final`), OSC (`ESC ] … BEL` or
/// `ESC \`) and two-byte `ESC x` sequences; carriage returns before a line feed are dropped.
pub fn strip_sequences(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                continue;
            }
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('[') => {
                for c in chars.by_ref() {
                    if ('\u{40}'..='\u{7e}').contains(&c) {
                        break;
                    }
                }
            }
            Some(']') => {
                while let Some(c) = chars.next() {
                    if c == '\u{7}' {
                        break;
                    }
                    if c == '\u{1b}' && chars.peek() == Some(&'\\') {
                        chars.next();
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn pty_error(error: impl std::fmt::Display) -> io::Error {
    io::Error::other(format!("pseudo terminal: {error}"))
}

/// A child process attached to a pseudo terminal (Unix pty or ConPTY).
pub struct PtyProcess {
    child: Box<dyn Child + Send + Sync>,
    master: Option<Box<dyn MasterPty + Send>>,
    writer: SharedWriter,
    /// The terminal output: standard output and standard error of the child, merged.
    pub output: Collector,
    exit: Option<Exit>,
}

impl PtyProcess {
    /// Opens a pseudo terminal of `rows` × `cols` and spawns `command` on it. On Unix the
    /// terminal becomes the child's controlling terminal, so byte `0x03` raises SIGINT.
    pub fn spawn(command: CommandBuilder, rows: u16, cols: u16) -> io::Result<Self> {
        let pair = native_pty_system()
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(pty_error)?;
        let child = pair.slave.spawn_command(command).map_err(pty_error)?;
        // The child holds the only slave handle, so the reader sees the end when it exits.
        drop(pair.slave);
        let writer: SharedWriter =
            Arc::new(Mutex::new(pair.master.take_writer().map_err(pty_error)?));
        let reader = pair.master.try_clone_reader().map_err(pty_error)?;
        let output = Collector::spawn(reader, Some(writer.clone()));
        Ok(Self {
            child,
            master: Some(pair.master),
            writer,
            output,
            exit: None,
        })
    }

    /// Writes `bytes` to the terminal input.
    pub fn send(&self, bytes: &[u8]) -> io::Result<()> {
        let mut w = self
            .writer
            .lock()
            .map_err(|_| io::Error::other("terminal writer poisoned"))?;
        w.write_all(bytes)?;
        w.flush()
    }

    /// Types `text` one character at a time with `delay` between characters, as a user does.
    pub fn type_text(&self, text: &str, delay: Duration) -> io::Result<()> {
        let mut buf = [0u8; 4];
        for c in text.chars() {
            self.send(c.encode_utf8(&mut buf).as_bytes())?;
            if !delay.is_zero() {
                std::thread::sleep(delay);
            }
        }
        Ok(())
    }

    /// The child's process ID.
    pub fn process_id(&self) -> Option<u32> {
        self.child.process_id()
    }

    /// Changes the terminal size.
    pub fn resize(&self, rows: u16, cols: u16) -> io::Result<()> {
        let master = self
            .master
            .as_ref()
            .ok_or_else(|| io::Error::other("the terminal is closed"))?;
        master
            .resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(pty_error)
    }

    /// The exit of the child if it has exited.
    pub fn try_wait(&mut self) -> io::Result<Option<Exit>> {
        if self.exit.is_none()
            && let Some(status) = self.child.try_wait()?
        {
            self.exit = Some(Exit::from_pty(&status));
        }
        Ok(self.exit.clone())
    }

    /// The child's process ID and its state from a non-blocking wait, for a hang report
    /// (C001-T-139): "running" or the exit.
    pub fn state_line(&mut self) -> String {
        let pid = self
            .process_id()
            .map_or_else(|| "unknown".to_owned(), |p| p.to_string());
        let state = match self.try_wait() {
            Ok(None) => "running".to_owned(),
            Ok(Some(exit)) => format!("exited ({exit:?})"),
            Err(e) => format!("unknown (non-blocking wait failed: {e})"),
        };
        format!("child process {pid}: {state}")
    }

    /// Waits up to `timeout` for the child to exit, then closes the terminal and collects the
    /// rest of its output. `None` when the child is still running; the caller takes the hang
    /// report's [`PtyProcess::state_line`] before it kills the child.
    pub fn wait_timeout(&mut self, timeout: Duration) -> io::Result<Option<Exit>> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(exit) = self.try_wait()? {
                self.close();
                return Ok(Some(exit));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Closes the terminal: ConPTY delivers the rest of the output and then ends the stream.
    fn close(&mut self) {
        // Output may still be in flight after the exit; give it a moment before closing.
        let _ = self.output.wait_closed(Duration::from_millis(200));
        self.master = None;
        let _ = self.output.wait_closed(Duration::from_secs(5));
    }

    /// Kills the child (no-op once it has exited).
    pub fn kill(&mut self) -> io::Result<()> {
        if self.try_wait()?.is_none() {
            self.child.kill()?;
            let _ = self.child.wait();
        }
        Ok(())
    }
}

impl Drop for PtyProcess {
    fn drop(&mut self) {
        let _ = self.kill();
    }
}
