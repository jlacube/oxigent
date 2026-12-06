//! Piped standard input (C001-T-080; C001-IF-004 "Piped input", C001-REQ-1236 to C001-REQ-1238).

use std::io::{self, Read};

/// The most piped bytes accepted: 10 485 760 (C001-REQ-1238).
pub const LIMIT: u64 = 10_485_760;

/// What a non-terminal standard input held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piped {
    /// Nothing, or white space only: no text.
    Blank,
    /// Text, decoded as UTF-8 (an invalid sequence becomes U+FFFD).
    Text(String),
    /// More than [`LIMIT`] bytes; reading stopped one byte past the limit.
    TooLarge,
}

/// Reads `input` to its end, or to one byte past the limit, so an endless stream ends too.
///
/// # Errors
///
/// A read error of standard input.
pub fn read(input: impl Read) -> io::Result<Piped> {
    let mut bytes = Vec::new();
    input.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Ok(Piped::TooLarge);
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Ok(if text.trim().is_empty() {
        Piped::Blank
    } else {
        Piped::Text(text)
    })
}

/// The user message of a run (C001-REQ-1236, C001-REQ-1237): the piped text followed by a blank
/// line and the prompt argument; either alone when the other is missing.
pub fn prompt(piped: Option<String>, argument: Option<String>) -> Option<String> {
    match (piped, argument) {
        (Some(text), Some(arg)) => Some(format!("{text}\n\n{arg}")),
        (Some(text), None) => Some(text),
        (None, arg) => arg,
    }
}
