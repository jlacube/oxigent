//! Bounded Bash output (C001-T-051; C001-IF-012 §9 "Size", C001-REQ-0322, C001-REQ-0323).
//!
//! Output above the limit L (30 000 characters for a success, 10 000 for a failure) is saved
//! whole to a spill file, cut at 64 MiB; the model receives the head and tail of it with a marker
//! naming the file between them, the whole within L.

use std::path::{Path, PathBuf};

/// The limit of a successful call's result text, in characters.
pub const SUCCESS_LIMIT: usize = 30_000;

/// The limit of a failed call's result text, in characters.
pub const FAILURE_LIMIT: usize = 10_000;

/// The largest spill file, in bytes.
pub const SPILL_CAP: usize = 64 * 1024 * 1024;

/// The line that states a spill file was cut.
pub const TRUNCATED_LINE: &str = "[spill file truncated at 64 MiB]";

/// The text the model receives for `output`, within `limit` characters; above the limit the
/// output is written to `spill` first. On a spill write error the excerpt names the error
/// instead of a path.
#[must_use]
pub fn bounded(output: &str, limit: usize, spill: &Path) -> String {
    let total = output.chars().count();
    if total <= limit {
        return output.to_owned();
    }
    let bytes = output.as_bytes();
    let truncated = bytes.len() > SPILL_CAP;
    let saved = match write_private(spill, &bytes[..bytes.len().min(SPILL_CAP)]) {
        Ok(()) => spill.display().to_string(),
        Err(e) => format!("(the spill file could not be written: {})", e.kind()),
    };
    // The marker's length depends on the omitted count, whose digits depend on the excerpt:
    // size the excerpt for the widest count.
    let marker = |omitted: usize| {
        let mut m = format!("\n… [{omitted} characters omitted; full output saved to {saved}] …\n");
        if truncated {
            m.push_str(TRUNCATED_LINE);
            m.push('\n');
        }
        m
    };
    let room = limit.saturating_sub(marker(total).chars().count());
    let head = room / 2;
    let tail = room - head;
    let omitted = total - head - tail;
    let head_text: String = output.chars().take(head).collect();
    let tail_text: String = output.chars().skip(total - tail).collect();
    format!("{head_text}{}{tail_text}", marker(omitted))
}

/// Writes the spill file owner-only (mode 0600 on Unix), through the open options of the session
/// store, as `SpillDir::write` does (C001-REQ-0907, C001-NFR-007; defect D-053).
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = oxigent_core::store::dir::private_file_options();
    options.write(true).create(true).truncate(true);
    std::io::Write::write_all(&mut options.open(path)?, bytes)
}

/// A spill path in the host's temporary directory for one call (the spill directory of
/// C001-T-054 takes its place).
#[must_use]
pub fn spill_path(tool_use_id: &str) -> PathBuf {
    let safe: String = tool_use_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    std::env::temp_dir().join(format!("oxigent-bash-{}-{safe}.txt", std::process::id()))
}
