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

/// Whether `sub` is approved by one of the allow `specs` (`None`: a bare `Bash` rule). A
/// subcommand that keeps its leading assignments matches only a specifier equal to its whole
/// text, `*` read as itself, and never a bare `Bash` rule (C001-REQ-0732; C001-IF-011 §4.3 item
/// 1, defect D-013).
#[must_use]
pub fn approved_by_rules(sub: &SubCommand, specs: &[Option<&str>]) -> bool {
    let Some(text) = sub.matching_text(Purpose::Approval) else {
        return false;
    };
    if sub.keeps_assignments() {
        return specs.contains(&Some(text.as_str()));
    }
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)] // test code

    use super::super::analyse;
    use super::*;

    fn first(command: &str) -> SubCommand {
        let Analysis::Parsed(mut subs) = analyse(command) else {
            panic!("parses: {command}")
        };
        subs.remove(0)
    }

    #[test]
    fn kept_assignments_match_allow_rules_by_equality_only() {
        // C001-IF-011 §4.3 item 1 (D-013).
        let sub = first("FOO=bar   make > /tmp/x");
        assert!(sub.keeps_assignments());
        assert_eq!(
            sub.matching_text(Purpose::Approval).as_deref(),
            Some("FOO=bar make"),
            "the words joined by one space, without the redirection"
        );
        assert!(approved_by_rules(&sub, &[Some("FOO=bar make")]));
        for spec in [
            None,
            Some("*"),
            Some("make"),
            Some("make *"),
            Some("FOO=bar *"),
            Some("FOO=bar make:*"),
        ] {
            assert!(!approved_by_rules(&sub, &[spec]), "{spec:?}");
        }
        // `*` is read as itself.
        let star = first("FOO=bar make *");
        assert!(approved_by_rules(&star, &[Some("FOO=bar make *")]));
        assert!(!approved_by_rules(
            &first("FOO=bar make x"),
            &[Some("FOO=bar make *")]
        ));
        // Wrappers are kept too, and assignments alone are their own text.
        let wrapped = first("FOO=bar timeout 5 make");
        assert_eq!(
            wrapped.matching_text(Purpose::Approval).as_deref(),
            Some("FOO=bar timeout 5 make")
        );
        assert_eq!(
            first("LANG=C").matching_text(Purpose::Approval).as_deref(),
            Some("LANG=C")
        );
        assert!(
            first("LANG=C").stripped(Purpose::Approval).is_none(),
            "not read-only"
        );
        // Deny and ask rules still see the text without assignments.
        assert_eq!(
            sub.matching_text(Purpose::Restriction)
                .as_deref()
                .map(|t| t.starts_with("make")),
            Some(true)
        );
        // A safe literal assignment is removed as before.
        let safe = first("LANG=C make");
        assert!(!safe.keeps_assignments());
        assert!(approved_by_rules(&safe, &[Some("make")]));
    }
}
