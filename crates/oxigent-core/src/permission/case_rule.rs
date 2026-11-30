//! The case rule of a path (C001-IF-011 §6; C001-ADR-008, contingency applied).
//!
//! - **Windows:** case-insensitive, the Win32 default; a per-directory flag is not consulted.
//! - **macOS:** unknown for every path. The check `pathconf(_PC_CASE_SENSITIVE)` needs a safe
//!   wrapper (C001-CON-16) and the pinned `nix` offers none for Apple targets (C001-T-003), so
//!   both comparisons run and the stricter outcome applies (Q-macoscase-01).
//! - **Linux and other Unix:** case-sensitive.
//!
//! The rule is decided per path at its deepest existing ancestor; with the decisions above it does
//! not depend on the path, so no file-system call is made.

use std::path::Path;

/// How path components compare at a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaseRule {
    /// Exact comparison.
    Sensitive,
    /// Comparison after `str::to_lowercase` of each side.
    Insensitive,
    /// Not known: both comparisons run and the stricter outcome applies.
    Unknown,
}

impl CaseRule {
    /// The comparisons to run: `false` for exact, `true` for lower-cased.
    #[must_use]
    pub fn comparisons(self) -> &'static [bool] {
        match self {
            Self::Sensitive => &[false],
            Self::Insensitive => &[true],
            Self::Unknown => &[false, true],
        }
    }
}

/// The case rule at `path` (C001-IF-011 §6).
#[must_use]
pub fn case_rule_at(_path: &Path) -> CaseRule {
    if cfg!(windows) {
        CaseRule::Insensitive
    } else if cfg!(target_os = "macos") {
        CaseRule::Unknown
    } else {
        CaseRule::Sensitive
    }
}
