//! Bash command analysis for permission rules (C001-IF-011 §4, C001-ADR-002; C001-T-039).
//!
//! [`analyse`] parses a command with the adapter over `brush-parser` (the only module naming
//! parser types) into the command model; [`matcher`] matches rule specifiers on it. The
//! construct table of the C001-T-004 spike stays as the adapter's regression suite.

mod adapter;
pub mod matcher;
pub mod model;
pub mod readonly;
pub mod redirect;

#[cfg(test)]
mod spike_tests;

pub use model::{Analysis, Purpose, SubCommand, Word};

/// Analyses a Bash command text: every simple command at any depth, or unparseable when the text
/// does not parse (C001-REQ-0729). Never panics, whatever the text (C001-DOD-024): a panic of the
/// parser counts as unparseable.
#[must_use]
pub fn analyse(command: &str) -> Analysis {
    let text = command.to_owned();
    match std::panic::catch_unwind(move || adapter::subcommands(&text)) {
        Ok(Ok(subcommands)) => Analysis::Parsed(subcommands),
        Ok(Err(_)) | Err(_) => Analysis::Unparseable,
    }
}
