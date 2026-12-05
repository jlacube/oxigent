//! C001-TC-037 and the C001-TC-005 extension, module level (C001-T-039): Bash rule matching on
//! the command model (C001-IF-011 §4.1 to §4.5) per example row of C001-TS-0735 to
//! C001-TS-0743, a differential check of word splitting against `bash`, and a property test that
//! no command text panics (C001-DOD-024). Runs no acceptance scenario: C001-T-120 adds the
//! scenarios as written, with the stub Bash tool, to this file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use oxigent_core::permission::bash::matcher::{
    all_approved, approved_by_rules, restriction_matches, specifier_matches,
};
use oxigent_core::permission::bash::model::SAFE_VARIABLES;
use oxigent_core::permission::bash::{Analysis, Purpose, analyse};
use proptest::prelude::*;

/// The outcome of a Bash call under deny, ask and allow specifiers, without the read-only set
/// (C001-T-040) and the engine's mode handling (C001-T-043).
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Denied,
    Asked,
    Silent,
}

fn specs<'a>(texts: &[&'a str]) -> Vec<Option<&'a str>> {
    texts.iter().map(|s| Some(*s)).collect()
}

fn outcome(command: &str, deny: &[&str], ask: &[&str], allow: &[&str]) -> Outcome {
    let (deny, ask, allow) = (specs(deny), specs(ask), specs(allow));
    let analysis = analyse(command);
    if restriction_matches(&analysis, command, &deny) {
        Outcome::Denied
    } else if restriction_matches(&analysis, command, &ask) {
        Outcome::Asked
    } else if all_approved(&analysis, |sub| approved_by_rules(sub, &allow)) {
        Outcome::Silent
    } else {
        Outcome::Asked
    }
}

fn subcommand_texts(command: &str) -> Vec<String> {
    match analyse(command) {
        Analysis::Parsed(subs) => subs.iter().map(|s| s.text.clone()).collect(),
        Analysis::Unparseable => panic!("{command:?} parses"),
    }
}

#[test]
fn bash_rules_wildcards_of_specifiers_ts_0735() {
    let rows = [
        ("make *", "make", true),
        ("make *", "make release", true),
        ("make *", "makefile-gen", false),
        ("make*", "makefile-gen", true),
        ("npm run:*", "npm run", true),
        ("npm run:*", "npm run build", true),
        ("git * main", "git push origin main", true),
        ("git * main", "git push origin dev", false),
    ];
    for (spec, command, expected) in rows {
        assert_eq!(
            specifier_matches(spec, command),
            expected,
            "{spec} on {command}"
        );
        let silent = outcome(command, &[], &[], &[spec]) == Outcome::Silent;
        assert_eq!(silent, expected, "allow {spec}, call {command}");
    }
    assert!(specifier_matches("*", ""));
    assert!(!specifier_matches("a*a", "a"));
    assert!(specifier_matches("echo 'a  b'", "echo 'a  b'"));
}

#[test]
fn bash_rules_one_unapproved_subcommand_asks_ts_0736() {
    for sep in [" && ", " || ", "; ", " | ", " |& ", " & ", "\n"] {
        let command = format!("make release{sep}curl https://example.com/");
        assert_eq!(subcommand_texts(&command).len(), 2, "{sep:?}");
        assert_eq!(
            outcome(&command, &[], &[], &["make release"]),
            Outcome::Asked,
            "{sep:?}"
        );
    }
}

#[test]
fn bash_rules_allowed_and_read_only_subcommands_ts_0737_module_level() {
    // The read-only set that approves `ls dist` arrives with C001-T-040; here, the allowed
    // subcommand is approved and `ls dist` is the only one left.
    let Analysis::Parsed(subs) = analyse("make release && ls dist") else {
        panic!("parses")
    };
    let allow = [Some("make release")];
    let unapproved: Vec<_> = subs
        .iter()
        .filter(|s| !approved_by_rules(s, &allow))
        .map(|s| s.matching_text(Purpose::Approval).unwrap())
        .collect();
    assert_eq!(unapproved, ["ls dist"]);
}

#[test]
fn bash_rules_deny_hidden_in_nested_constructs_ts_0738() {
    for command in [
        "echo ok; rm -rf build",
        "(cd /work/proj && rm -rf build)",
        "echo $(rm -rf build)",
        "echo `rm -rf build`",
        "for d in build; do rm -rf $d; done",
    ] {
        assert_eq!(
            outcome(command, &["rm *"], &[], &["echo *"]),
            Outcome::Denied,
            "{command}"
        );
    }
}

#[test]
fn bash_rules_unparseable_commands_ts_0739() {
    let rows = [
        ("make release &&", Outcome::Asked),
        ("echo \"x; rm -rf ~", Outcome::Asked),
        ("rm -rf build &&", Outcome::Denied),
    ];
    for (command, expected) in rows {
        assert_eq!(analyse(command), Analysis::Unparseable, "{command}");
        assert_eq!(
            outcome(command, &["rm *"], &[], &["make release"]),
            expected,
            "{command}"
        );
    }
}

#[test]
fn bash_rules_wrapper_commands_ts_0740() {
    let rows = [
        ("timeout 30 make release", Outcome::Silent),
        ("nice -n 10 make release", Outcome::Silent),
        ("nohup make release", Outcome::Silent),
        ("stdbuf -oL make release", Outcome::Silent),
        ("command make release", Outcome::Silent),
        ("time make release", Outcome::Silent),
        ("timeout 5 rm -rf build", Outcome::Denied),
        ("find build -name \"*.o\" | xargs rm", Outcome::Denied),
        ("npx make release", Outcome::Asked),
        ("docker exec app make release", Outcome::Asked),
        ("direnv exec . make release", Outcome::Asked),
        // More forms of §4.3 item 2.
        (
            "timeout -s KILL --foreground 1m make release",
            Outcome::Silent,
        ),
        ("timeout --kill-after=5 -v 30 make release", Outcome::Silent),
        ("time -p nice -5 nohup make release", Outcome::Silent),
        ("nice --adjustment=3 make release", Outcome::Silent),
        ("stdbuf -o L --error=0 make release", Outcome::Silent),
        ("command -p make release", Outcome::Silent),
        ("builtin make release", Outcome::Silent),
        ("noglob make release", Outcome::Silent),
        ("xargs -0 rm", Outcome::Asked),
        ("env make release", Outcome::Asked),
        ("sudo make release", Outcome::Asked),
        ("command -v make", Outcome::Asked),
    ];
    for (command, expected) in rows {
        assert_eq!(
            outcome(command, &["rm *"], &[], &["make release"]),
            expected,
            "{command}"
        );
    }
}

#[test]
fn bash_rules_assignments_before_denied_or_asked_commands_ts_0741() {
    let rows = [
        ("FOO=1 rm -rf build", Outcome::Denied),
        ("A=1 B=\"x y\" rm -rf build", Outcome::Denied),
        ("GIT_TRACE=1 git push origin main", Outcome::Asked),
    ];
    for (command, expected) in rows {
        assert_eq!(
            outcome(command, &["rm *"], &["git push *"], &[]),
            expected,
            "{command}"
        );
    }
}

#[test]
fn bash_rules_safe_list_assignments_keep_allow_rules_ts_0742() {
    for name in SAFE_VARIABLES {
        let command = format!("{name}=1 make release");
        assert_eq!(
            outcome(&command, &[], &[], &["make release"]),
            Outcome::Silent,
            "{command}"
        );
        // A value that is not literal defeats the allow rule.
        for value in ["$HOME", "`id`", "$(id)", "<(id)"] {
            let command = format!("{name}={value} make release");
            assert_eq!(
                outcome(&command, &[], &[], &["make release"]),
                Outcome::Asked,
                "{command}"
            );
        }
    }
    assert_eq!(
        outcome("LANG=C TZ=UTC make release", &[], &[], &["make release"]),
        Outcome::Silent
    );
}

#[test]
fn bash_rules_other_assignments_defeat_allow_rules_ts_0743() {
    for command in [
        "PATH=/tmp/evil:$PATH make release",
        "IFS=/ make release",
        "LD_PRELOAD=/tmp/x.so ls",
        "DYLD_INSERT_LIBRARIES=/tmp/x.dylib ls",
        "NOT_ON_LIST=1 make release",
        "LANG=C PATH=/x make release",
    ] {
        assert_eq!(
            outcome(command, &[], &[], &["make release", "ls"]),
            Outcome::Asked,
            "{command}"
        );
        let Analysis::Parsed(subs) = analyse(command) else {
            panic!("parses")
        };
        assert!(
            subs[0].stripped(Purpose::Approval).is_none(),
            "not read-only either: {command}"
        );
        assert!(subs[0].stripped(Purpose::Restriction).is_some());
    }
}

#[test]
fn bash_rules_matching_text_collapses_unquoted_white_space() {
    let Analysis::Parsed(subs) = analyse("  FOO=1   git   log  'a   b'  \"c  d\"  x\\ \\ y  ")
    else {
        panic!("parses")
    };
    assert_eq!(
        subs[0].matching_text(Purpose::Restriction).unwrap(),
        "git log 'a   b' \"c  d\" x\\ \\ y"
    );
    // Assignments after the command name are arguments, not leading assignments.
    let Analysis::Parsed(subs) = analyse("make X=1") else {
        panic!("parses")
    };
    assert_eq!(
        subs[0].matching_text(Purpose::Approval).unwrap(),
        "make X=1"
    );
}

#[test]
fn bash_rules_a_bare_bash_rule_matches_every_command() {
    let analysis = analyse("echo a && rm b");
    assert!(restriction_matches(&analysis, "echo a && rm b", &[None]));
    assert!(all_approved(&analysis, |s| approved_by_rules(s, &[None])));
    assert!(
        !all_approved(&analyse(""), |_| true),
        "no subcommand: nothing approved"
    );
}

// ---- differential check against bash (word splitting) ---------------------------------------

/// The bash of this runner: Git Bash on Windows (Q-winshell-01), `bash` elsewhere.
fn bash() -> Option<std::path::PathBuf> {
    if cfg!(windows) {
        let git = std::path::PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");
        git.is_file().then_some(git)
    } else {
        Some("bash".into())
    }
}

fn arg_piece() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z0-9_./-]{1,5}",
        "'[a-z ;&|]{0,5}'".prop_map(|s| s),
        "\"[a-z ;&|]{0,5}\"".prop_map(|s| s),
        "[;&| ]".prop_map(|c| format!("\\{c}")),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn bash_rules_word_splitting_agrees_with_bash(
        args in proptest::collection::vec(proptest::collection::vec(arg_piece(), 1..3), 0..5),
    ) {
        let Some(bash) = bash() else { return Ok(()) };
        let args: Vec<String> = args.into_iter().map(|pieces| pieces.concat()).collect();
        let command = format!("printf '%s\\n' {}", args.join(" "));
        let Analysis::Parsed(subs) = analyse(&command) else {
            panic!("{command:?} parses")
        };
        prop_assert_eq!(subs.len(), 1, "{}", command);
        let output = std::process::Command::new(bash).arg("-c").arg(&command).output().unwrap();
        prop_assert!(output.status.success(), "{}", command);
        let lines = String::from_utf8_lossy(&output.stdout).lines().count();
        // printf with no argument still prints one empty line.
        let expected = (subs[0].words.len() - 2).max(1);
        prop_assert_eq!(lines, expected, "{}", command);
    }
}

// ---- no panic on any command text (C001-DOD-024) --------------------------------------------

proptest! {
    #[test]
    fn bash_rules_no_command_text_panics(command in any::<String>()) {
        let analysis = analyse(&command);
        let _ = restriction_matches(&analysis, &command, &[Some("rm *"), None]);
        let _ = all_approved(&analysis, |s| approved_by_rules(s, &[Some("a*b")]));
    }

    #[test]
    fn bash_rules_no_shell_like_text_panics(command in "[a-z $()`'\"|&;<>{}\\[\\]*=\\\\\n-]{0,40}") {
        let analysis = analyse(&command);
        let _ = restriction_matches(&analysis, &command, &[Some("rm *")]);
        if let Analysis::Parsed(subs) = &analysis {
            for sub in subs {
                let _ = sub.matching_text(Purpose::Approval);
                let _ = sub.matching_text(Purpose::Restriction);
            }
        }
    }
}

// ---- C001-T-120: the C001-TC-037 scenarios and the C001-TC-005 extension as written --------------
// The stub Bash tool never starts a shell (`60-test-plan.md` §8 rule 3): "no process is started"
// and "the directory still exists" hold whenever the stub did not run.

mod common;

use common::settings::{Project, Seen, seen};
use oxigent_protocol::{
    PermissionMode,
    RuleBehavior::{Allow, Ask, Deny},
};

async fn bash_seen(
    rules: &[(oxigent_protocol::RuleBehavior, &str)],
    mode: Option<PermissionMode>,
    command: &str,
) -> Seen {
    let p = Project::new("bash");
    std::fs::create_dir_all(p.cwd.join("build")).unwrap();
    std::fs::create_dir_all(p.cwd.join("dist")).unwrap();
    let outcome = seen(
        &p,
        rules,
        mode,
        "Bash",
        serde_json::json!({"command": command}),
        true,
    )
    .await;
    assert!(p.cwd.join("build").exists());
    outcome
}

#[tokio::test]
async fn bash_rules_scenario_wildcards_ts_0735() {
    for (rule, command, expected) in [
        ("Bash(make *)", "make", Seen::Silent),
        ("Bash(make *)", "make release", Seen::Silent),
        ("Bash(make *)", "makefile-gen", Seen::Asked),
        ("Bash(make*)", "makefile-gen", Seen::Silent),
        ("Bash(npm run:*)", "npm run", Seen::Silent),
        ("Bash(npm run:*)", "npm run build", Seen::Silent),
        ("Bash(git * main)", "git push origin main", Seen::Silent),
        ("Bash(git * main)", "git push origin dev", Seen::Asked),
    ] {
        assert_eq!(
            bash_seen(&[(Allow, rule)], None, command).await,
            expected,
            "{rule} {command}"
        );
    }
}

#[tokio::test]
async fn bash_rules_scenario_compound_with_one_unapproved_subcommand_ts_0736() {
    for sep in [" && ", " || ", "; ", " | ", " |& ", " & ", "\n"] {
        let command = format!("make release{sep}curl https://example.com/");
        assert_eq!(
            bash_seen(&[(Allow, "Bash(make release)")], None, &command).await,
            Seen::Asked,
            "{sep:?}"
        );
    }
}

#[tokio::test]
async fn bash_rules_scenario_allowed_and_read_only_together_ts_0737() {
    assert_eq!(
        bash_seen(
            &[(Allow, "Bash(make release)")],
            None,
            "make release && ls dist"
        )
        .await,
        Seen::Silent
    );
}

#[tokio::test]
async fn bash_rules_scenario_deny_hidden_in_nested_constructs_ts_0738() {
    for command in [
        "echo ok; rm -rf build",
        "(cd /work/proj && rm -rf build)",
        "echo $(rm -rf build)",
        "echo `rm -rf build`",
        "for d in build; do rm -rf $d; done",
    ] {
        let rules = [(Deny, "Bash(rm *)"), (Allow, "Bash(echo *)")];
        assert_eq!(
            bash_seen(&rules, Some(PermissionMode::AcceptEdits), command).await,
            Seen::Denied,
            "{command}"
        );
    }
}

#[tokio::test]
async fn bash_rules_scenario_unparseable_commands_ts_0739() {
    for (command, expected) in [
        ("make release &&", Seen::Asked),
        ("echo \"x; rm -rf ~", Seen::Asked),
        ("rm -rf build &&", Seen::Denied),
    ] {
        let rules = [(Allow, "Bash(make release)"), (Deny, "Bash(rm *)")];
        assert_eq!(
            bash_seen(&rules, None, command).await,
            expected,
            "{command}"
        );
    }
}

#[tokio::test]
async fn bash_rules_scenario_wrapper_commands_ts_0740() {
    for (command, expected) in [
        ("timeout 30 make release", Seen::Silent),
        ("nice -n 10 make release", Seen::Silent),
        ("nohup make release", Seen::Silent),
        ("stdbuf -oL make release", Seen::Silent),
        ("command make release", Seen::Silent),
        ("time make release", Seen::Silent),
        ("timeout 5 rm -rf build", Seen::Denied),
        ("find build -name \"*.o\" | xargs rm", Seen::Denied),
        ("npx make release", Seen::Asked),
        ("docker exec app make release", Seen::Asked),
        ("direnv exec . make release", Seen::Asked),
    ] {
        let rules = [(Allow, "Bash(make release)"), (Deny, "Bash(rm *)")];
        assert_eq!(
            bash_seen(&rules, None, command).await,
            expected,
            "{command}"
        );
    }
}

#[tokio::test]
async fn bash_rules_scenario_assignments_before_a_denied_or_asked_command_ts_0741() {
    for (command, expected) in [
        ("FOO=1 rm -rf build", Seen::Denied),
        ("A=1 B=\"x y\" rm -rf build", Seen::Denied),
        ("GIT_TRACE=1 git push origin main", Seen::Asked),
    ] {
        let rules = [(Deny, "Bash(rm *)"), (Ask, "Bash(git push *)")];
        assert_eq!(
            bash_seen(&rules, None, command).await,
            expected,
            "{command}"
        );
    }
}

#[tokio::test]
async fn bash_rules_scenario_a_safe_list_assignment_keeps_the_allow_rule_ts_0742() {
    for v in SAFE_VARIABLES {
        let command = format!("{v}=1 make release");
        assert_eq!(
            bash_seen(&[(Allow, "Bash(make release)")], None, &command).await,
            Seen::Silent,
            "{v}"
        );
    }
}

#[tokio::test]
async fn bash_rules_scenario_other_assignments_defeat_allow_rules_ts_0743() {
    for command in [
        "PATH=/tmp/evil:$PATH make release",
        "IFS=/ make release",
        "LD_PRELOAD=/tmp/x.so ls",
        "DYLD_INSERT_LIBRARIES=/tmp/x.dylib ls",
        "NOT_ON_LIST=1 make release",
        // Rows 6 and 7 (C001-T-133; critic CR-93): `LANG` with no literal value, and `LANG`
        // beside a name off the list, keep every leading assignment.
        "LANG=$X make release",
        "LANG=C NOT_ON_LIST=1 make release",
    ] {
        assert_eq!(
            bash_seen(&[(Allow, "Bash(make release)")], None, command).await,
            Seen::Asked,
            "{command}"
        );
    }
}
