//! Windows part of the `terminal` module (C001-ADR-010): the event-level drain of the console
//! input buffer through `crossterm_winapi` (it has no flush method; `10-strategy.md` §5 row) and
//! the console-mode query of standard error through `winapi-util`.

use std::io;

use super::ModeQuery;

/// `ENABLE_VIRTUAL_TERMINAL_PROCESSING`.
const VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

/// The virtual-key code of Enter.
const VK_RETURN: u16 = 0x0D;

/// Reads console input records from `CONIN$` until none is pending, a partial line included;
/// returns the number of Enter key-downs among them. Fails where there is no console (mintty).
#[allow(
    dead_code,
    reason = "called through discard_pending_input by later prompts"
)]
pub fn drain() -> io::Result<usize> {
    use crossterm_winapi::{Console, Handle, InputRecord};
    let console = Console::from(Handle::current_in_handle()?);
    let mut enters = 0;
    while console.number_of_console_input_events()? > 0 {
        for record in console.read_console_input()? {
            if let InputRecord::KeyEvent(key) = record
                && key.key_down
                && key.virtual_key_code == VK_RETURN
            {
                enters += 1;
            }
        }
    }
    Ok(enters)
}

/// TEMPORARY (C001-T-139 step 2, D-052; return after the closing-count reset): the number of
/// input events waiting in the console input buffer, read only (not consumed).
pub fn stdin_pending_events() -> Option<u32> {
    use crossterm_winapi::{Console, Handle};
    Console::from(Handle::current_in_handle().ok()?)
        .number_of_console_input_events()
        .ok()
}

/// TEMPORARY (C001-T-139 step 2, D-052): the console mode of the standard-input handle, read only.
pub fn stdin_mode() -> Option<u32> {
    use crossterm_winapi::{ConsoleMode, Handle};
    ConsoleMode::from(Handle::current_in_handle().ok()?)
        .mode()
        .ok()
}

/// How long the console reader waits before it checks the input buffer again (Q-adr010-01).
const POLL: std::time::Duration = std::time::Duration::from_millis(10);

/// The console reader of standard input (C001-T-139 step 3, D-052; C001-ADR-010 as amended by
/// Q-adr010-01). A cooked console read could stay pending with input waiting in the buffer
/// (d052-repro 48004076871, attempt 17). This reader holds no read pending: it polls the number of
/// waiting input events every 10 ms and takes events one at a time only once one exists, so a
/// line's later keys stay in the buffer for the next read and for the discard of C001-T-083. The
/// line editor builds the line and echoes it to the console screen (`CONOUT$`), as the cooked read
/// did; the console mode is never changed.
pub struct ConsoleLines {
    console: crossterm_winapi::Console,
    editor: super::line_editor::LineEditor,
    /// The console screen, for the echo; `None` when it cannot be opened.
    echo: Option<std::fs::File>,
    /// The bytes of a completed line not yet handed to the caller.
    out: Vec<u8>,
}

impl ConsoleLines {
    /// The reader on the standard-input handle, when that handle is a console.
    pub fn open() -> Option<Self> {
        use crossterm_winapi::{Console, Handle};
        let console = Console::from(Handle::input_handle().ok()?);
        console.number_of_console_input_events().ok()?;
        let echo = std::fs::OpenOptions::new().write(true).open("CONOUT$").ok();
        Some(Self {
            console,
            editor: super::line_editor::LineEditor::default(),
            echo,
            out: Vec::new(),
        })
    }

    /// Takes key events until a line or the end of input is complete: the line's bytes with a
    /// line feed, or `None` at the end of input.
    fn next_line(&mut self) -> io::Result<Option<Vec<u8>>> {
        use super::line_editor::{Key, Step};
        use crossterm_winapi::InputRecord;
        loop {
            if self.console.number_of_console_input_events()? == 0 {
                std::thread::sleep(POLL);
                continue;
            }
            let InputRecord::KeyEvent(key) = self.console.read_single_input_event()? else {
                continue;
            };
            let key = Key {
                down: key.key_down,
                repeat: key.repeat_count,
                virtual_key: key.virtual_key_code,
                unit: key.u_char,
            };
            let step = match &mut self.echo {
                Some(screen) => self.editor.key(key, screen),
                None => self.editor.key(key, &mut io::sink()),
            };
            match step {
                Step::Pending => {}
                Step::Line(line) => {
                    let mut bytes = line.into_bytes();
                    bytes.push(b'\n');
                    return Ok(Some(bytes));
                }
                Step::End => return Ok(None),
            }
        }
    }
}

impl io::Read for ConsoleLines {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.out.is_empty() {
            match self.next_line()? {
                Some(line) => self.out = line,
                None => return Ok(0),
            }
        }
        let n = buf.len().min(self.out.len());
        buf[..n].copy_from_slice(&self.out[..n]);
        self.out.drain(..n);
        Ok(n)
    }
}

/// The console mode of the standard-error handle, read only.
pub fn stderr_mode() -> ModeQuery {
    match winapi_util::console::mode(winapi_util::HandleRef::stderr()) {
        Ok(mode) if mode & VIRTUAL_TERMINAL_PROCESSING != 0 => ModeQuery::VirtualTerminal,
        Ok(_) => ModeQuery::NoVirtualTerminal,
        Err(_) => ModeQuery::Failed,
    }
}
