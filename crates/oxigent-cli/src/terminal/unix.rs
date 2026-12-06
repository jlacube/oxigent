//! Linux and macOS part of the `terminal` module (C001-ADR-010): `nix` `tcflush`.

use std::io;

use super::ModeQuery;

/// Flushes the terminal input queue of standard input, a partial line included. Returns 0:
/// complete lines were already read and queued by the reader.
#[allow(
    dead_code,
    reason = "called through discard_pending_input by later prompts"
)]
pub fn drain() -> io::Result<usize> {
    use nix::sys::termios::{FlushArg, tcflush};
    tcflush(io::stdin(), FlushArg::TCIFLUSH).map_err(io::Error::from)?;
    Ok(0)
}

/// Unix has no console mode.
pub fn stderr_mode() -> ModeQuery {
    ModeQuery::Unix
}
