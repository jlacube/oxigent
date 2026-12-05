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

/// For deny and ask rules: whether any of `specs` matches any subcommand, through its matching
/// text or its unquoted matching text (C001-IF-011 §4.4; defect D-036), or, for an unparseable
/// command, the whole command text. A bare `Bash` or `*` rule is the specifier `None` and matches
/// every Bash call, also one without a subcommand (§2; defect D-030).
#[must_use]
pub fn restriction_matches(analysis: &Analysis, command: &str, specs: &[Option<&str>]) -> bool {
    let matches = |text: &str| {
        specs
            .iter()
            .any(|spec| spec.is_none_or(|spec| specifier_matches(spec, text)))
    };
    match analysis {
        Analysis::Unparseable => matches(&collapse(command)),
        Analysis::Parsed(subcommands) => {
            specs.iter().any(Option::is_none)
                || subcommands
                    .iter()
                    .any(|sub| sub.restriction_texts().iter().any(|text| matches(text)))
        }
    }
}

/// Whether `sub` is approved by one of the allow `specs` (`None`: a bare `Bash` rule). A
/// subcommand that keeps its leading assignments, an evaluating subcommand and an evaluating
/// construct match only a specifier equal to their matching text, `*` read as itself, and never
/// a bare `Bash` rule (C001-REQ-0732; C001-IF-011 §4.2, §4.3 item 1; defects D-013, D-027).
#[must_use]
pub fn approved_by_rules(sub: &SubCommand, specs: &[Option<&str>]) -> bool {
    let Some(text) = sub.matching_text(Purpose::Approval) else {
        return false;
    };
    if sub.exact_only() {
        return specs.contains(&Some(text.as_str()));
    }
    specs
        .iter()
        .any(|spec| spec.is_none_or(|spec| specifier_matches(spec, &text)))
}

/// For allow rules (and, from C001-T-040, the read-only set): whether every subcommand that needs
/// approval passes `approved`. An unparseable command or one without such a subcommand (a command
/// of redirections only) is never approved (C001-IF-011 §4.2, §4.4 "Empty matching text").
#[must_use]
pub fn all_approved(analysis: &Analysis, approved: impl Fn(&SubCommand) -> bool) -> bool {
    match analysis {
        Analysis::Unparseable => false,
        Analysis::Parsed(subcommands) => {
            let mut needed = subcommands.iter().filter(|s| s.needs_approval()).peekable();
            needed.peek().is_some() && needed.all(approved)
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

    /// The matching text of the words alone (C001-IF-011 §4.4 table; defect D-019).
    #[test]
    fn matching_text_holds_no_redirection() {
        for (command, text) in [
            ("rm -rf build 2>/dev/null", "rm -rf build"),
            ("rm 2>/dev/null -rf build", "rm -rf build"),
            ("2>/dev/null rm -rf build", "rm -rf build"),
            ("make > /tmp/x", "make"),
            ("  cargo   build  'a  b'  2>&1", "cargo build 'a  b'"),
        ] {
            let sub = first(command);
            assert_eq!(
                sub.matching_text(Purpose::Restriction).as_deref(),
                Some(text)
            );
            assert_eq!(sub.matching_text(Purpose::Approval).as_deref(), Some(text));
        }
        let kept = first("FOO=bar make > /tmp/x");
        assert_eq!(
            kept.matching_text(Purpose::Restriction).as_deref(),
            Some("make")
        );
        assert_eq!(
            kept.matching_text(Purpose::Approval).as_deref(),
            Some("FOO=bar make")
        );
    }

    /// The unquoted matching text (§4.4 "Texts for deny and ask rules"; defect D-036).
    #[test]
    fn unquoted_texts_see_through_quotes_exec_and_env() {
        for (command, unquoted) in [
            ("\"rm\" -rf build", "rm -rf build"),
            ("r\\m -rf build", "rm -rf build"),
            ("$'\\x72m' -rf build", "rm -rf build"),
            ("exec rm -rf build", "rm -rf build"),
            ("exec -a x rm -rf build", "rm -rf build"),
            ("env rm -rf build", "rm -rf build"),
            ("env -i PATH=/bin rm -rf build", "rm -rf build"),
            ("env -- rm -rf build", "rm -rf build"),
            ("\"timeout\" 5 rm -rf build", "rm -rf build"),
            ("env nice rm -rf build", "rm -rf build"),
            ("echo \"rm -rf build\"", "echo rm -rf build"),
            ("env -S 'rm -rf build'", "env -S rm -rf build"),
            ("echo $RM", "echo $RM"),
        ] {
            assert_eq!(
                first(command).unquoted_text().as_deref(),
                Some(unquoted),
                "{command}"
            );
        }
        // Allow rules keep the text as written.
        assert_eq!(
            first("exec rm x")
                .matching_text(Purpose::Approval)
                .as_deref(),
            Some("exec rm x")
        );
    }

    /// Empty texts and bare rules (§2, §4.4 "Empty matching text"; defect D-030).
    #[test]
    fn bare_rules_match_every_command_and_specifiers_the_empty_text() {
        for command in ["FOO=bar", "> out.txt", "[[ -n x ]]"] {
            let analysis = analyse(command);
            assert!(
                restriction_matches(&analysis, command, &[None]),
                "{command}"
            );
        }
        let analysis = analyse("FOO=bar");
        assert!(restriction_matches(&analysis, "FOO=bar", &[Some("*")]));
        assert!(!restriction_matches(&analysis, "FOO=bar", &[Some("FOO=*")]));
        // Redirections only: no subcommand for allow rules.
        assert!(!all_approved(&analyse("> out.txt"), |_| true));
        assert!(all_approved(&analyse("make && > out.txt"), |s| {
            s.matching_text(Purpose::Approval).as_deref() == Some("make")
        }));
    }

    /// Evaluating constructs and subcommands (§4.2; defect D-027).
    #[test]
    fn evaluating_parts_have_their_kind_and_text() {
        use super::super::model::Kind;
        let kinds = |command: &str| -> Vec<(Kind, String)> {
            let Analysis::Parsed(subs) = analyse(command) else {
                panic!("parses: {command}")
            };
            subs.iter()
                .map(|s| {
                    (
                        s.kind,
                        s.matching_text(Purpose::Approval).unwrap_or_default(),
                    )
                })
                .collect()
        };
        assert_eq!(
            kinds("[[  'a[$(id)]'   -eq 0 ]] && ls"),
            [
                (Kind::Construct, "[[ 'a[$(id)]' -eq 0 ]]".to_owned()),
                (Kind::Simple, "ls".to_owned()),
            ]
        );
        assert_eq!(
            kinds("((  n > 1 ))")[0],
            (Kind::Construct, "(( n > 1 ))".to_owned())
        );
        assert_eq!(
            kinds("for ((i = 0; i < 3; i++)); do ls; done")[0],
            (Kind::Construct, "for ((i = 0; i < 3; i++))".to_owned())
        );
        assert_eq!(kinds("coproc NAME { cat; }")[0].1, "coproc NAME");
        assert_eq!(kinds("cat <<< $((n))")[1].1, "<<< $((n))");
        assert_eq!(kinds("printf -v PATH %s ./bin")[0].0, Kind::Evaluating);
        assert_eq!(kinds("printf '%s\\n' a b")[0].0, Kind::Simple);
        assert_eq!(kinds("printf '%d\\n' 42")[0].0, Kind::Simple);
        assert_eq!(kinds("unset 'a[$(id)]'")[0].0, Kind::Evaluating);
        assert_eq!(kinds("awk '{ n[$1]++ }' f")[0].0, Kind::Simple);
        assert_eq!(kinds("echo ${x:='a[$(id)]'}")[0].0, Kind::Evaluating);
        assert_eq!(kinds("echo ${x:-y} $HOME")[0].0, Kind::Simple);
        assert_eq!(kinds("ls {PATH}>/dev/null")[0].0, Kind::Evaluating);
        // No construct for a plain `[[ … ]]`: only its file-test operands, which no rule matches
        // (§5 "File tests of `[[ … ]]`"; defect D-026).
        assert_eq!(
            kinds("[[ -f Cargo.toml ]]"),
            [(Kind::FileTests, String::new())]
        );
    }

    /// Literal words (§5 "Literal words"; defect D-025).
    #[test]
    fn literal_words() {
        use super::super::model::literal;
        for word in ["{/etc/passwd,x}", "x{1..3}.txt", "=ls", "@(a|b).txt"] {
            assert_eq!(literal(word), None, "{word}");
        }
        for (word, value) in [("'a{b,c}.txt'", "a{b,c}.txt"), ("HEAD@{1}", "HEAD@{1}")] {
            assert_eq!(literal(word).as_deref(), Some(value), "{word}");
        }
    }

    /// Bash rules that name a redirection (§3; critic CR-83).
    #[test]
    fn rules_that_name_a_redirection() {
        use super::super::names_redirection;
        for spec in ["curl * > *", "*2>&1*", "make > /tmp/x", "echo *>*"] {
            assert!(names_redirection(spec), "{spec}");
        }
        for spec in [
            "(( n > 1 ))",
            "<<< $((n))",
            "diff <(*) *",
            "echo $(a > b)",
            "make",
        ] {
            assert!(!names_redirection(spec), "{spec}");
        }
    }
}
