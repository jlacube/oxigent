//! C001-TC-109 (C001-T-134): matching texts of Bash subcommands (C001-IF-011 §3, §4.2 to §4.4;
//! defects D-019, D-024, D-027, D-030, D-036, D-037).
//!
//! The stub Bash tool never starts a shell (`60-test-plan.md` §8 rule 3): "the directory still
//! exists" holds whenever the stub did not run.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use common::settings::{
    Accepted, Project, Seen, accepted, ask_context, observe, opts, recording_deny,
};
use oxigent_core::permission::gate::AskReason;
use oxigent_protocol::{
    Diagnostic, PermissionMode,
    RuleBehavior::{self, Allow, Ask, Deny},
};
use serde_json::{Value, json};

/// A project with the directory `build` and the files `x`, `f` and `notes.txt` in W.
fn workspace(name: &str) -> Project {
    let p = Project::new(name);
    std::fs::create_dir_all(p.cwd.join("build")).unwrap();
    for file in ["x", "f", "notes.txt"] {
        std::fs::write(p.cwd.join(file), "x").unwrap();
    }
    p
}

fn bash(command: &str) -> Value {
    json!({ "command": command })
}

/// One Bash call under option `rules` and `mode`, with the recording callback: the outcome and
/// the warnings of the diagnostics channel. Checks that `build` still exists.
async fn outcome(
    rules: &[(RuleBehavior, &str)],
    mode: Option<PermissionMode>,
    command: &str,
) -> (Seen, Vec<Diagnostic>) {
    let p = workspace("match");
    let (handler, asked) = recording_deny();
    let s = p.start_with(
        &p.cwd,
        &[],
        false,
        None,
        Some(handler),
        &opts(&p, rules, mode),
    );
    let log = std::sync::Arc::clone(&s.log);
    let seen = observe(s.engine, &asked, "Bash", bash(command)).await;
    assert!(
        p.cwd.join("build").exists(),
        "{command}: build still exists"
    );
    let warnings = log.lock().unwrap().clone();
    (seen, warnings)
}

async fn seen(rules: &[(RuleBehavior, &str)], command: &str) -> Seen {
    outcome(rules, None, command).await.0
}

fn never_matches(warnings: &[Diagnostic]) -> usize {
    warnings
        .iter()
        .filter(|d| {
            d.code
                .as_ref()
                .is_some_and(|c| c == "permissions.rule_never_matches")
        })
        .count()
}

async fn accepted_bash(rules: &[(RuleBehavior, &str)], command: &str) -> Accepted {
    let p = workspace("accept");
    accepted(&p, &opts(&p, rules, None), "Bash", bash(command)).await
}

#[tokio::test]
async fn bash_matching_a_redirection_hides_no_subcommand_ts_07508() {
    for command in [
        "rm -rf build 2>/dev/null",
        "rm 2>/dev/null -rf build",
        "2>/dev/null rm -rf build",
        "rm -rf build >/dev/null 2>&1",
        "echo hi >&$(rm -rf build)",
    ] {
        assert_eq!(
            seen(&[(Allow, "Bash(rm *)"), (Deny, "Bash(rm -rf *)")], command).await,
            Seen::Denied,
            "{command}"
        );
    }
}

#[tokio::test]
async fn bash_matching_evaluating_parts_need_their_equal_rule_ts_07515() {
    let rows: [(&[&str], &str, Seen); 16] = [
        (&["Bash(ls)"], "[[ 'a[$(id)]' -eq 0 ]] && ls", Seen::Asked),
        (&["Bash(*)"], "[[ 'a[$(id)]' -eq 0 ]] && ls", Seen::Asked),
        (&["Bash([[ *)"], "[[ 'a[$(id)]' -eq 0 ]] && ls", Seen::Asked),
        (&["Bash"], "[[ 'a[$(id)]' -eq 0 ]] && ls", Seen::Asked),
        (
            &["Bash([[ 'a[$(id)]' -eq 0 ]])"],
            "[[ 'a[$(id)]' -eq 0 ]] && ls",
            Seen::Silent,
        ),
        (
            &["Bash([[ 'a[$(id)]' -eq 0 ]])"],
            "[[  'a[$(id)]'   -eq 0 ]] && ls",
            Seen::Silent,
        ),
        (
            &["Bash((( n > 1 )))", "Bash(make)"],
            "((  n > 1 )) || make",
            Seen::Silent,
        ),
        (
            &["Bash(for ((i = 0; i < 3; i++)))"],
            "for ((i = 0; i < 3; i++)); do ls; done",
            Seen::Silent,
        ),
        (
            &["Bash(printf *)"],
            "printf -v PATH %s ./bin; ls",
            Seen::Asked,
        ),
        (
            &["Bash(echo *)"],
            "echo ${x:='a[$(id)]'} $((x))",
            Seen::Asked,
        ),
        (&["Bash(let *)"], "let n=n+1", Seen::Asked),
        (&["Bash(unset *)"], "unset 'a[$(id)]'", Seen::Asked),
        (
            &["Bash(sed *)"],
            "sed -n '/[a-z]$/p' notes.txt",
            Seen::Silent,
        ),
        (&["Bash(awk *)"], "awk '{ n[$1]++ }' f", Seen::Silent),
        (&["Bash(let n=n+1)"], "let n=n+1", Seen::Silent),
        (&["Bash(printf *)"], "printf '%s\\n' a b", Seen::Silent),
    ];
    for (rules, command, expected) in rows {
        let rules: Vec<(RuleBehavior, &str)> = rules.iter().map(|r| (Allow, *r)).collect();
        let (got, warnings) = outcome(&rules, None, command).await;
        assert_eq!(got, expected, "{rules:?} on {command}");
        assert_eq!(never_matches(&warnings), 0, "{rules:?}: no warning");
    }
}

#[tokio::test]
async fn bash_matching_accepting_the_exact_rule_approves_the_same_call_ts_07516() {
    let rows: [(&[&str], &str, &[&str]); 11] = [
        (
            &[],
            "(( n > 1 )) || make",
            &["Bash((( n > 1 )))", "Bash(make)"],
        ),
        (
            &["Bash(ls)"],
            "[[ 'a[$(id)]' -eq 0 ]] && ls",
            &["Bash([[ 'a[$(id)]' -eq 0 ]])"],
        ),
        (
            &["Bash(printf *)"],
            "printf -v PATH %s ./bin; ls",
            &["Bash(printf -v PATH %s ./bin)"],
        ),
        (
            &["Bash(echo *)"],
            "echo ${x:='a[$(id)]'} $((x))",
            &["Bash(echo ${x:='a[$(id)]'} $((x)))"],
        ),
        (&["Bash(let *)"], "let n=n+1", &["Bash(let n=n+1)"]),
        (
            &["Bash(unset *)"],
            "unset 'a[$(id)]'",
            &["Bash(unset 'a[$(id)]')"],
        ),
        (
            &["Bash(declare *)"],
            "declare -i 'x=1+a[$(id)]'",
            &["Bash(declare -i 'x=1+a[$(id)]')"],
        ),
        (
            &[],
            "case $((n)) in 1) ls;; esac",
            &["Bash(case $((n)) in)"],
        ),
        (&[], "case x in a|${y:=b}) ls;; esac", &["Bash(a|${y:=b})"]),
        (&[], "cat <<< $((n))", &["Bash(<<< $((n)))"]),
        (&[], "coproc NAME { cat; }", &["Bash(coproc NAME)"]),
    ];
    for (rules, command, expected) in rows {
        let rules: Vec<(RuleBehavior, &str)> = rules.iter().map(|r| (Allow, *r)).collect();
        let got = accepted_bash(&rules, command).await;
        assert_eq!(got.rules, expected, "{command}");
        assert!(
            got.approved_again,
            "{command}: the suggestion approves the same call"
        );
    }
}

#[tokio::test]
async fn bash_matching_substitutions_in_expansions_headers_and_cases_ts_07517() {
    for command in [
        "echo ${x:-$(rm -rf build)}",
        "echo ${x:+`rm -rf build`}",
        "echo $(( $(rm -rf build) + 1 ))",
        "(( $(rm -rf build) + 1 ))",
        "for ((i = $(rm -rf build); i < 1; i++)); do echo; done",
        "for ((i = 0; i < $(rm -rf build); i++)); do echo; done",
        "case x in $(rm -rf build)) echo;; esac",
        "case $(rm -rf build) in x) echo;; esac",
        "[[ -n ${x:-$(rm -rf build)} ]] && echo",
        "cat <<< ${x:-$(rm -rf build)}",
    ] {
        assert_eq!(
            seen(
                &[(Deny, "Bash(rm -rf *)"), (Allow, "Bash(echo *)")],
                command
            )
            .await,
            Seen::Denied,
            "{command}"
        );
    }
}

#[tokio::test]
async fn bash_matching_a_hidden_substitution_needs_its_own_rule_ts_07518() {
    let rows: [(&str, &[&str]); 1] = [("echo ${x:-$(rm -rf build)}", &["Bash(rm -rf build)"])];
    for (command, expected) in rows {
        let got = accepted_bash(&[(Allow, "Bash(echo *)")], command).await;
        assert_eq!(got.rules, expected, "{command}");
        assert!(
            got.approved_again,
            "{command}: the suggestion approves the same call"
        );
    }
}

/// Rows 2 and 3 of C001-TS-07518 expect `Bash(id)`, but `id` is read-only (C001-IF-011 §5):
/// defect D-041, raised by C001-T-134; the rows run as written once it is answered.
#[tokio::test]
#[ignore = "D-041"]
async fn bash_matching_a_hidden_substitution_rows_2_and_3_ts_07518() {
    let rows: [(&str, &[&str]); 2] = [
        (
            "for ((i = $(id); i < 1; i++)); do ls; done",
            &["Bash(for ((i = $(id); i < 1; i++)))", "Bash(id)"],
        ),
        ("case x in $(id)) ls;; esac", &["Bash(id)"]),
    ];
    for (command, expected) in rows {
        let got = accepted_bash(&[(Allow, "Bash(echo *)")], command).await;
        assert_eq!(got.rules, expected, "{command}");
        assert!(
            got.approved_again,
            "{command}: the suggestion approves the same call"
        );
    }
}

#[tokio::test]
async fn bash_matching_rules_on_commands_without_matching_text_ts_07519() {
    let bypass = Some(PermissionMode::BypassPermissions);
    let rows: [(Option<PermissionMode>, RuleBehavior, &str, &str, Seen); 7] = [
        (None, Deny, "Bash", "FOO=bar", Seen::Denied),
        (None, Deny, "Bash(*)", "FOO=bar", Seen::Denied),
        (None, Deny, "*", "PATH=./bin", Seen::Denied),
        (bypass.clone(), Deny, "Bash", "FOO=bar", Seen::Denied),
        (bypass, Deny, "Bash", "[[ -n x ]]", Seen::Denied),
        (None, Ask, "Bash", "FOO=bar", Seen::Asked),
        (None, Deny, "Bash(FOO=*)", "FOO=bar", Seen::Asked),
    ];
    for (mode, kind, rule, command, expected) in rows {
        let (got, _) = outcome(&[(kind, rule)], mode.clone(), command).await;
        assert_eq!(got, expected, "{mode:?} {kind:?} {rule} on {command}");
    }
    // Row 6: the decision reason names the ask rule.
    let p = workspace("ts07519");
    let context = ask_context(
        &p,
        &opts(&p, &[(Ask, "Bash")], None),
        "Bash",
        &bash("FOO=bar"),
    )
    .expect("asks");
    match context.reason {
        AskReason::AskRule { rule } => assert_eq!(rule.to_string(), "Bash"),
        other => panic!("row 6: {other:?}"),
    }
}

#[tokio::test]
async fn bash_matching_deny_and_ask_see_through_quotes_exec_and_env_ts_07522() {
    let rows: [(RuleBehavior, &str, Seen); 14] = [
        (Deny, "\"rm\" -rf build", Seen::Denied),
        (Deny, "'rm' -rf build", Seen::Denied),
        (Deny, "r\\m -rf build", Seen::Denied),
        (Deny, "$'\\x72m' -rf build", Seen::Denied),
        (Deny, "exec rm -rf build", Seen::Denied),
        (Deny, "exec -a x rm -rf build", Seen::Denied),
        (Deny, "env rm -rf build", Seen::Denied),
        (Deny, "env -i PATH=/bin rm -rf build", Seen::Denied),
        (Deny, "env -- rm -rf build", Seen::Denied),
        (Deny, "\"timeout\" 5 rm -rf build", Seen::Denied),
        (Deny, "env nice rm -rf build", Seen::Denied),
        (Ask, "exec rm -rf build", Seen::Asked),
        (Deny, "echo \"rm -rf build\"", Seen::Silent),
        (Deny, "env -S 'rm -rf build'", Seen::Asked),
    ];
    for (kind, command, expected) in rows {
        assert_eq!(
            seen(&[(kind, "Bash(rm -rf *)")], command).await,
            expected,
            "{kind:?} on {command}"
        );
    }
    // Row 12: no suggestion, the reason names the ask rule.
    let p = workspace("ts07522");
    let context = ask_context(
        &p,
        &opts(&p, &[(Ask, "Bash(rm -rf *)")], None),
        "Bash",
        &bash("exec rm -rf build"),
    )
    .expect("asks");
    assert!(context.suggestions.is_empty());
    match context.reason {
        AskReason::AskRule { rule } => assert_eq!(rule.to_string(), "Bash(rm -rf *)"),
        other => panic!("row 12: {other:?}"),
    }
}

#[tokio::test]
async fn bash_matching_rules_match_the_text_as_written_ts_07523() {
    let rows: [(RuleBehavior, &str, &str, Seen); 7] = [
        (Allow, "Bash(rm *)", "rm x", Seen::Silent),
        (Allow, "Bash(rm *)", "exec rm x", Seen::Asked),
        (Allow, "Bash(rm *)", "env rm x", Seen::Asked),
        (Allow, "Bash(rm *)", "\"rm\" x", Seen::Asked),
        (Deny, "Bash(env *)", "env FOO=1 make", Seen::Denied),
        (Deny, "Bash(exec *)", "exec rm x", Seen::Denied),
        (
            Deny,
            "Bash(git commit -m \"wip\"*)",
            "git commit -m \"wip\"",
            Seen::Denied,
        ),
    ];
    for (kind, rule, command, expected) in rows {
        assert_eq!(
            seen(&[(kind, rule)], command).await,
            expected,
            "{rule} on {command}"
        );
    }
}

/// Rows 5 and 6 of C001-TS-0732: a Bash rule that names a redirection is ignored with one
/// warning naming it (C001-IF-011 §3; critic CR-83).
#[tokio::test]
async fn bash_matching_rules_that_name_a_redirection_are_ignored_ts_0732() {
    let rows = [
        ("deny", "Bash(echo *>*)", "echo \"a>b\"", Seen::Silent),
        ("allow", "Bash(make > /tmp/x)", "make > /tmp/x", Seen::Asked),
    ];
    for (kind, rule, command, expected) in rows {
        let p = workspace("ts0732");
        let (handler, asked) = recording_deny();
        let programmatic = json!({ "permissions": { kind: [rule] } });
        let s = p.start_with(
            &p.cwd,
            &[],
            false,
            Some(programmatic),
            Some(handler),
            &opts(&p, &[], None),
        );
        let log = std::sync::Arc::clone(&s.log);
        let got = observe(s.engine, &asked, "Bash", bash(command)).await;
        assert_eq!(got, expected, "{rule} on {command}");
        let warnings = log.lock().unwrap().clone();
        let naming: Vec<&Diagnostic> = warnings
            .iter()
            .filter(|d| never_matches(std::slice::from_ref(*d)) == 1)
            .collect();
        assert_eq!(naming.len(), 1, "{rule}: one warning: {warnings:?}");
        assert!(naming[0].message.contains(rule), "{rule}: {:?}", naming[0]);
    }
}
