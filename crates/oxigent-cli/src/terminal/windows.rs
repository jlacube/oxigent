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

/// The console mode of the standard-error handle, read only.
pub fn stderr_mode() -> ModeQuery {
    match winapi_util::console::mode(winapi_util::HandleRef::stderr()) {
        Ok(mode) if mode & VIRTUAL_TERMINAL_PROCESSING != 0 => ModeQuery::VirtualTerminal,
        Ok(_) => ModeQuery::NoVirtualTerminal,
        Err(_) => ModeQuery::Failed,
    }
}
