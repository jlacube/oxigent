//! Matching Bash rule specifiers on the command model (C001-IF-011 §3 Bash row, §4.2 to §4.4).
//!
//! - `*` matches any characters, none included; a trailing ` *` or `:*` also matches the command
//!   without arguments (`Bash(make *)` matches `make`; `Bash(npm run:*)` matches `npm run` and
//!   `npm run build`) (C001-REQ-0726).
//! - Deny and ask rules apply when they match any subcommand; an unparseable command is matched
//!   on its whole text (C001-REQ-0727, C001-REQ-0729).
//! - Allow rules approve only when every subcommand is approved (C001-REQ-0727).

use super::model::{Analysis, Purpose, SubCommand, collapse};

/// Whether the Bash specifier `spec` matches the matching text `text`.
#[must_use]
pub fn specifier_matches(spec: &str, text: &str) -> bool {
    let spec = match spec.strip_suffix(":*") {
        Some(prefix) => format!("{prefix} *"),
        None => spec.to_owned(),
    };
    if let Some(prefix) = spec.strip_suffix(" *")
        && text == prefix
    {
        return true;
    }
    wildcard(&spec, text)
}

/// `*` matches any run of characters; everything else is literal.
fn wildcard(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    let [first, middle @ .., last] = parts.as_slice() else {
        return pattern == text;
    };
    let Some(mut rest) = text.strip_prefix(first) else {
        return false;
    };
    for part in middle {
        match rest.find(part) {
            Some(index) => rest = &rest[index + part.len()..],
            None => return false,
        }
    }
    rest.len() >= last.len() && rest.ends_with(last)
}

/// For deny and ask rules: whether any of `specs` matches any subcommand, or, for an unparseable
/// command, the whole command text. A bare `Bash` rule is the specifier `None` and matches every
/// command.
#[must_use]
pub fn restriction_matches(analysis: &Analysis, command: &str, specs: &[Option<&str>]) -> bool {
    let matches = |text: &str| {
        specs
            .iter()
            .any(|spec| spec.is_none_or(|spec| specifier_matches(spec, text)))
    };
    match analysis {
        Analysis::Unparseable => matches(&collapse(command)),
        Analysis::Parsed(subcommands) => subcommands.iter().any(|sub| {
            sub.matching_text(Purpose::Restriction)
                .is_some_and(|text| matches(&text))
        }),
    }
}

/// Whether `sub` is approved by one of the allow `specs` (`None`: a bare `Bash` rule). An
/// unsafe leading assignment makes it match no allow rule (C001-REQ-0732).
#[must_use]
pub fn approved_by_rules(sub: &SubCommand, specs: &[Option<&str>]) -> bool {
    let Some(text) = sub.matching_text(Purpose::Approval) else {
        return false;
    };
    specs
        .iter()
        .any(|spec| spec.is_none_or(|spec| specifier_matches(spec, &text)))
}

/// For allow rules (and, from C001-T-040, the read-only set): whether every subcommand passes
/// `approved`. An unparseable command or one without subcommands is never approved.
#[must_use]
pub fn all_approved(analysis: &Analysis, approved: impl Fn(&SubCommand) -> bool) -> bool {
    match analysis {
        Analysis::Unparseable => false,
        Analysis::Parsed(subcommands) => {
            !subcommands.is_empty() && subcommands.iter().all(approved)
        }
    }
}
