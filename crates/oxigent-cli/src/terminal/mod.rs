//! The `terminal` module of C001-ADR-010 (C001-T-083; C001-IF-004 "Terminal input" and "Terminal
//! state"): discard pending terminal input before a prompt, and decide whether standard error
//! interprets control sequences, so that the restore sequence is written. Safe APIs only
//! (C001-CON-16); the console-mode result, the terminal check of standard error, the input
//! drain and the restore writer's output are injectable for tests.

use std::collections::VecDeque;
use std::io::{self, IsTerminal, Write};

#[cfg(any(windows, test))]
mod line_editor;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

/// Windows: the console reader of standard input (C001-T-139 step 3, D-052; C001-ADR-010 as
/// amended by Q-adr010-01), or `None` when standard input is no console (a pipe, a file, or
/// mintty without a pseudo console), where the standard read applies.
#[cfg(windows)]
pub fn console_lines() -> Option<impl std::io::Read + Send + 'static> {
    windows::ConsoleLines::open()
}

/// The restore sequence of C001-IF-004 "Terminal state", in its order: scroll region (with the
/// cursor saved and restored), SGR 0, G0 US-ASCII selected, replace mode, autowrap on, cursor
/// visible, open hyperlink closed, palette and default colours reset.
pub const RESTORE: &str = concat!(
    "\x1b7\x1b[r\x1b8",
    "\x1b[0m",
    "\x1b(B\x0f",
    "\x1b[4l",
    "\x1b[?7h",
    "\x1b[?25h",
    "\x1b]8;;\x1b\\",
    "\x1b]104\x1b\\\x1b]110\x1b\\\x1b]111\x1b\\",
);

/// TEMPORARY (C001-T-139 step 2, D-052): with `OXIGENT_DIAG_CONSOLE_MODE` set, Windows writes the
/// console mode of standard input to standard error before each read of a line, so a hang report
/// shows the mode at the read that never returned. Removed when step 3 ends.
#[cfg_attr(not(windows), allow(dead_code))] // its callers are Windows-only
pub fn diag_console_mode(at: &str) {
    #[cfg(windows)]
    if std::env::var_os("OXIGENT_DIAG_CONSOLE_MODE").is_some() {
        let mode =
            windows::stdin_mode().map_or_else(|| "failed".to_owned(), |m| format!("0x{m:x}"));
        // The events still waiting in the console input buffer: an answer that a pending read
        // has not taken shows here; a record taken by another reader does not.
        let pending =
            windows::stdin_pending_events().map_or_else(|| "failed".to_owned(), |n| n.to_string());
        let _ = writeln!(
            io::stderr(),
            "[diag {at}: stdin console mode {mode}, {pending} input event(s) waiting]"
        );
    }
    #[cfg(not(windows))]
    let _ = at;
}

/// TEMPORARY (C001-T-139 step 2, D-052): with `OXIGENT_DIAG_CONSOLE_MODE` set, marks a line read
/// as pending (`true`) or done (`false`); while one is pending, a watcher thread writes the
/// stdin console mode every 2 s, so a hang report shows whether the mode changes during the read.
pub fn diag_pending(on: bool) {
    #[cfg(windows)]
    if std::env::var_os("OXIGENT_DIAG_CONSOLE_MODE").is_some() {
        use std::sync::atomic::{AtomicBool, Ordering};
        static PENDING: AtomicBool = AtomicBool::new(false);
        static WATCHER: std::sync::Once = std::sync::Once::new();
        PENDING.store(on, Ordering::SeqCst);
        WATCHER.call_once(|| {
            let _ = std::thread::Builder::new()
                .name("oxigent-diag".to_owned())
                .spawn(|| {
                    loop {
                        std::thread::sleep(std::time::Duration::from_secs(2));
                        if PENDING.load(Ordering::SeqCst) {
                            diag_console_mode("read pending");
                        }
                    }
                });
        });
    }
    #[cfg(not(windows))]
    let _ = on;
}

/// The console-mode answer for the standard-error handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code, reason = "each platform constructs only its own variants")]
pub enum ModeQuery {
    /// Linux and macOS: no console mode; a terminal interprets control sequences.
    Unix,
    /// Windows: the query succeeded with `ENABLE_VIRTUAL_TERMINAL_PROCESSING` set.
    VirtualTerminal,
    /// Windows: the query succeeded without it.
    NoVirtualTerminal,
    /// Windows: the query failed, for example under Git Bash's mintty without a pseudo console.
    Failed,
}

/// Whether standard error interprets control sequences: never when it is not a terminal; on a
/// terminal unless the console mode says virtual terminal processing is off. A failed query on
/// a terminal handle counts as interpreting (Q-mintty-01).
pub fn interprets(stderr_is_terminal: bool, mode: ModeQuery) -> bool {
    stderr_is_terminal && mode != ModeQuery::NoVirtualTerminal
}

/// The console mode of the standard-error handle on this platform; never changed.
pub fn stderr_mode() -> ModeQuery {
    #[cfg(unix)]
    return unix::stderr_mode();
    #[cfg(windows)]
    return windows::stderr_mode();
}

/// What the restore decision reads about standard error: the terminal check and the
/// console-mode query result. Tests inject both (C001-T-083, C001-DOD-037).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StderrState {
    /// Whether standard error is a terminal, as `std::io::IsTerminal` reports it.
    pub is_terminal: bool,
    /// The console mode of the standard-error handle.
    pub mode: ModeQuery,
}

impl StderrState {
    /// The state of this process's standard error.
    pub fn of_process() -> Self {
        Self {
            is_terminal: io::stderr().is_terminal(),
            mode: stderr_mode(),
        }
    }

    /// [`interprets`] for this state.
    pub fn interprets(self) -> bool {
        interprets(self.is_terminal, self.mode)
    }
}

/// The restore writer: writes [`RESTORE`] on `err` when standard output has received a control
/// character (`armed`) and standard error interprets control sequences (`state`). Returns
/// whether it wrote the sequence.
pub fn write_restore(armed: bool, state: StderrState, err: &mut impl Write) -> io::Result<bool> {
    if !(armed && state.interprets()) {
        return Ok(false);
    }
    err.write_all(RESTORE.as_bytes())?;
    err.flush()?;
    Ok(true)
}

/// Drops the reader's queued lines, then drains the terminal's input with `drain`, which
/// returns the number of complete lines (Enter key-downs) it removed. A failing drain is
/// ignored (best effort, Q-mintty-01). Returns the number of discarded lines for ERR-CLI-009.
pub fn discard_with(
    queue: &mut VecDeque<String>,
    drain: impl FnOnce() -> io::Result<usize>,
) -> usize {
    let queued = queue.len();
    queue.clear();
    queued + drain().unwrap_or(0)
}

/// [`discard_with`] with the platform drain: `tcflush(stdin, TCIFLUSH)` on Linux and macOS
/// (counts no line: the line discipline holds no complete line once the reader has read it);
/// the event-level drain of the console input buffer on Windows (counts Enter key-downs). The
/// queue hook of the line reader (C001-T-084) calls it.
pub fn discard_pending_input(queue: &mut VecDeque<String>) -> usize {
    #[cfg(unix)]
    return discard_with(queue, unix::drain);
    #[cfg(windows)]
    return discard_with(queue, windows::drain);
}
