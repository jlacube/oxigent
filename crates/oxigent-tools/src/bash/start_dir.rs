//! The start-directory check before each Bash command (C001-T-122; C001-IF-012 §9
//! "Start-directory check", "Working directory gone too"; C001-REQ-0531, C001-REQ-0513).
//!
//! When the session's current directory is no longer an existing directory, the command starts
//! in the primary working directory W instead, which becomes the current directory, and the
//! result gets the reset notice. When W is gone too, the command is not run: the call gives the
//! `not_found` error result naming W, without a notice, and the current directory stays as it
//! was.

use std::path::{Path, PathBuf};

/// The text of the error result when W is gone too (ERR-TOOL-009).
#[must_use]
pub fn working_dir_gone(primary: &Path) -> String {
    format!(
        "Working directory {} does not exist; the command was not run.",
        primary.display()
    )
}

/// Where a command starts: `Ok((dir, reset))` with `reset` true when `start` was gone and `W`
/// takes its place; `Err` when W is gone too.
///
/// # Errors
///
/// The `not_found` text naming W.
pub fn check(start: &Path, primary: &Path) -> Result<(PathBuf, bool), String> {
    if start.is_dir() {
        return Ok((start.to_path_buf(), false));
    }
    if primary.is_dir() {
        Ok((primary.to_path_buf(), true))
    } else {
        Err(working_dir_gone(primary))
    }
}
