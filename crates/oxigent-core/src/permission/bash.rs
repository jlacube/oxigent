//! Bash command analysis for permission rules (C001-IF-011 §4, C001-ADR-002; C001-T-039).
//!
//! [`analyse`] parses a command with the adapter over `brush-parser` (the only module naming
//! parser types) into the command model; [`matcher`] matches rule specifiers on it. The
//! construct table of the C001-T-004 spike stays as the adapter's regression suite.

mod adapter;
pub mod matcher;
pub mod model;
pub mod nesting;
pub mod readonly;
pub mod redirect;

#[cfg(test)]
mod spike_tests;

pub use model::{Analysis, Purpose, SubCommand, Word};

/// Whether a Bash rule specifier names a redirection (C001-IF-011 §3 "Bash rules that name a
/// redirection"; critic CR-83): parsed as a command text, each `*` an ordinary character, it
/// parses and one of its own simple or compound commands carries a redirection, a duplication
/// included, a here-document and a here-string excepted; one inside a command or process
/// substitution does not count. A specifier that does not parse names none.
#[must_use]
pub fn names_redirection(specifier: &str) -> bool {
    if nesting::too_deep(specifier, 0, nesting::MAX_LEVELS) {
        return false;
    }
    let text = specifier.to_owned();
    std::panic::catch_unwind(move || adapter::names_redirection(&text)).unwrap_or(false)
}

/// Analyses a Bash command text: every simple command at any depth, or unparseable when the text
/// does not parse (C001-REQ-0729). Never panics, whatever the text (C001-DOD-024): a panic of the
/// parser counts as unparseable. A text that nests more than [`nesting::MAX_LEVELS`] levels in all
/// is unparseable without being parsed, so the analysis never overflows its stack (C001-IF-011
/// §4.1 "Nesting bound"; defect D-031).
#[must_use]
pub fn analyse(command: &str) -> Analysis {
    if nesting::too_deep(command, 0, nesting::MAX_LEVELS) {
        return Analysis::Unparseable;
    }
    let text = command.to_owned();
    match std::panic::catch_unwind(move || adapter::subcommands(&text)) {
        Ok(Ok(subcommands)) => Analysis::Parsed(subcommands),
        Ok(Err(_)) | Err(_) => Analysis::Unparseable,
    }
}
