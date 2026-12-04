//! Suggested permission updates for the callback (C001-IF-011 §9; C001-REQ-0749, C001-REQ-0768).
//!
//! Each suggestion is the narrowest allow rule that names the call's own target, with destination
//! `Session`; never a working directory, never a mode change:
//!
//! | Call | Rule |
//! |---|---|
//! | Bash | `Bash(<matching text>)` for each subcommand not yet approved, then the Read or Edit rules of each redirection or `tee` target that asked (built by the engine from the decision) |
//! | Write, Edit | `Edit(/<path relative to the primary working directory>)`, or `Edit(//<absolute path>)` outside it |
//! | Read, Glob, Grep | `Read(//<absolute path>)` (the search path for Glob and Grep); `Read(/<relative path>)` inside the primary working directory |
//! | WebFetch | `WebFetch(domain:<host>)` |
//! | any other tool | `<tool name>` |
//!
//! Paths are written in the text of §8 "Text of the forms" (`/` separators); the pattern
//! characters `*`, `?`, `[`, `]`, `{`, `}` and `\` are escaped with `\` so the rule names that
//! path only, and an update with a rule that cannot be written is dropped (§9). A
//! path call gets the rule for the lexical form of its path and, when it differs under the case
//! rule of §6 at the path, the rule for the resolved form, lexical first, in one update (§9 "Both
//! forms"; Q-suggestforms-01, defect D-008). A call that an ask rule or a protected path sent to
//! the callback gets no suggestion (§9 "Ask rules and protected paths", C001-REQ-0772).

use oxigent_protocol::{
    PermissionRule, PermissionUpdate, PermissionUpdateKind, RuleBehavior, UpdateDestination,
};

use super::case_rule::CaseRule;
use super::path::PathForms;

/// `path` with the pattern characters `*`, `?`, `[`, `]`, `{`, `}` and `\` escaped by `\`
/// (C001-IF-011 §9 "Paths in suggested rules"; defect D-020). Parentheses are no pattern
/// characters and are kept.
#[must_use]
pub fn escape_pattern(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for c in path.chars() {
        if matches!(c, '*' | '?' | '[' | ']' | '{' | '}' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The path part of a Read or Edit rule for the lexical path `path` (`/`-separated):
/// `/<relative>` below the primary working directory `cwd`, else `//<absolute>`.
#[must_use]
pub fn path_specifier(path: &str, cwd: &str) -> String {
    let cwd = cwd.strip_suffix('/').unwrap_or(cwd);
    match path
        .strip_prefix(cwd)
        .and_then(|rest| rest.strip_prefix('/'))
    {
        Some(relative) if !relative.is_empty() => format!("/{}", escape_pattern(relative)),
        _ => absolute_specifier(path),
    }
}

/// `//<absolute path>`: `//` followed by the path's text without its first `/`, escaped.
fn absolute_specifier(path: &str) -> String {
    let absolute = path.strip_prefix('/').unwrap_or(path);
    format!("//{}", escape_pattern(absolute))
}

/// The path parts of the suggested rules for a path with the forms `path`, the primary working
/// directory having the forms `cwd` (C001-IF-011 §9 "Both forms"): the lexical form's, then the
/// resolved form's (taken against the resolved form of `cwd`) unless the two texts are equal
/// under `case`, the case rule of §6 at the path (without regard to case when insensitive,
/// exactly otherwise, also when the rule is unknown).
#[must_use]
pub fn form_specifiers(path: &PathForms, cwd: &PathForms, case: CaseRule) -> Vec<String> {
    let lexical = path_specifier(path.lexical(), cwd.lexical());
    let mut out = vec![lexical.clone()];
    if let Some(resolved) = path.resolved() {
        let second = match cwd.resolved() {
            Some(base) => path_specifier(resolved, base),
            None => absolute_specifier(resolved),
        };
        let equal = match case {
            CaseRule::Insensitive => second.to_lowercase() == lexical.to_lowercase(),
            CaseRule::Sensitive | CaseRule::Unknown => second == lexical,
        };
        if !equal {
            out.push(second);
        }
    }
    out
}

/// One `AddRules` allow update with destination `Session` for `rules`; `None` when there is none,
/// or when a rule cannot be written: its text form does not parse back, under C001-IF-011 §2, to
/// the same rule, for example a specifier with unbalanced parentheses (§9 "Rules that cannot be
/// written"; Q-parenpath-02). The whole update is then dropped.
#[must_use]
pub fn add_rules(rules: &[(&str, Option<String>)]) -> Option<PermissionUpdate> {
    let rules: Vec<PermissionRule> = rules
        .iter()
        .map(|(tool, spec)| {
            let rule = PermissionRule::new(*tool, spec.clone()).ok()?;
            let back = rule.to_string().parse::<PermissionRule>().ok()?;
            (back == rule).then_some(rule)
        })
        .collect::<Option<_>>()?;
    (!rules.is_empty()).then(|| {
        PermissionUpdate::new(
            PermissionUpdateKind::AddRules {
                behavior: RuleBehavior::Allow,
                rules,
            },
            UpdateDestination::Session,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forms(lexical: &str, resolved: Option<&str>) -> PathForms {
        PathForms::from_text(lexical.to_owned(), resolved.map(str::to_owned))
    }

    #[test]
    fn a_link_gives_a_rule_per_form_lexical_first() {
        let cwd = forms("/work/proj", Some("/work/proj"));
        let read = forms("/home/u/link/notes.txt", Some("/data/real/notes.txt"));
        assert_eq!(
            form_specifiers(&read, &cwd, CaseRule::Sensitive),
            ["//home/u/link/notes.txt", "//data/real/notes.txt"]
        );
        // Below the primary working directory: each form against the same form of the directory.
        let cwd = forms("/var/w/proj", Some("/private/var/w/proj"));
        let write = forms(
            "/var/w/proj/out/r.txt",
            Some("/private/var/w/proj/out/r.txt"),
        );
        assert_eq!(
            form_specifiers(&write, &cwd, CaseRule::Unknown),
            ["/out/r.txt"],
            "both relative texts are equal"
        );
        let linked = forms("/var/w/proj/out/r.txt", Some("/data/out/r.txt"));
        assert_eq!(
            form_specifiers(&linked, &cwd, CaseRule::Unknown),
            ["/out/r.txt", "//data/out/r.txt"]
        );
    }

    #[test]
    fn windows_texts_and_letter_case() {
        let cwd = forms("C:/work/proj", Some("C:/work/proj"));
        // An absolute Read rule on Windows: `//C:/…`.
        let read = forms("C:/Users/u/NOTES.txt", Some("C:/Users/u/notes.txt"));
        assert_eq!(
            form_specifiers(&read, &cwd, CaseRule::Insensitive),
            ["//C:/Users/u/NOTES.txt"],
            "forms differing only in letter case give one rule on Windows"
        );
        assert_eq!(
            form_specifiers(&read, &cwd, CaseRule::Sensitive),
            ["//C:/Users/u/NOTES.txt", "//C:/Users/u/notes.txt"],
            "and two where case matters"
        );
        assert_eq!(
            form_specifiers(&read, &cwd, CaseRule::Unknown).len(),
            2,
            "and two where the case rule is unknown (macOS)"
        );
        // An 8.3 short name resolves to its long name.
        let short = forms("C:/PROGRA~1/a.txt", Some("C:/Program Files/a.txt"));
        assert_eq!(
            form_specifiers(&short, &cwd, CaseRule::Insensitive),
            ["//C:/PROGRA~1/a.txt", "//C:/Program Files/a.txt"]
        );
    }

    #[test]
    fn a_unc_path_gives_two_rules() {
        let cwd = forms("C:/work/proj", Some("C:/work/proj"));
        let unc = forms("//server/share/a.txt", Some("//?/UNC/server/share/a.txt"));
        let rules = form_specifiers(&unc, &cwd, CaseRule::Insensitive);
        assert_eq!(rules.len(), 2, "{rules:?}");
        assert_eq!(rules[0], "///server/share/a.txt");
    }

    #[test]
    fn braces_are_escaped_and_parentheses_kept() {
        assert_eq!(escape_pattern("data/a{b}.txt"), r"data/a\{b\}.txt");
        assert_eq!(escape_pattern("data/a(1).txt"), "data/a(1).txt");
        assert_eq!(
            path_specifier("/data/a{b,c}.txt", "/work/proj"),
            r"//data/a\{b,c\}.txt"
        );
    }

    fn rule_texts(update: &PermissionUpdate) -> Vec<String> {
        match &update.kind {
            PermissionUpdateKind::AddRules { rules, .. } => {
                rules.iter().map(ToString::to_string).collect()
            }
            other => panic!("add rules: {other:?}"),
        }
    }

    #[test]
    fn a_rule_that_cannot_be_written_drops_the_whole_update() {
        let balanced = add_rules(&[("Read", Some("//data/a(1).txt".to_owned()))]);
        assert_eq!(
            rule_texts(&balanced.unwrap()),
            ["Read(//data/a(1).txt)"],
            "balanced parentheses are written as they are"
        );
        for rules in [
            vec![("Read", Some("//data/a(b.txt".to_owned()))],
            vec![("Bash", Some("make \")\"".to_owned()))],
            vec![
                ("Bash", Some("make".to_owned())),
                ("Edit", Some("//tmp/a(b".to_owned())),
            ],
        ] {
            assert!(add_rules(&rules).is_none(), "{rules:?}");
        }
        assert!(add_rules(&[]).is_none(), "no rule, no update");
    }

    #[test]
    fn no_resolved_form_gives_the_lexical_rule_only() {
        let cwd = forms("/work/proj", Some("/work/proj"));
        let path = forms("/work/proj/a.txt", None);
        assert_eq!(
            form_specifiers(&path, &cwd, CaseRule::Sensitive),
            ["/a.txt"]
        );
    }
}
