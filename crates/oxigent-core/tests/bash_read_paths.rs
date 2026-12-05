//! C001-TC-114 (C001-T-135): read-only Bash paths — inputs the check cannot see, directory
//! changes, option spellings (C001-IF-011 §4.3, §5; defects D-026, D-029): C001-TS-07521,
//! C001-TS-07528 to C001-TS-07531.
//!
//! The stub Bash tool never starts a shell (`60-test-plan.md` §8 rule 3), so "still exists" and
//! "unchanged" hold whenever the stub did not run. W is a repository made with `git init`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)
#![allow(clippy::type_complexity)] // row tables

mod common;

use std::path::Path;
use std::process::Command;

use common::settings::{
    Accepted, Opts, Project, Seen, accepted, ask_context, observe, recording_deny,
};
use oxigent_protocol::{
    PermissionMode,
    RuleBehavior::{self, Allow, Deny},
};
use serde_json::{Value, json};

const HOOK: &str = "#!/bin/sh\nexit 0\n";

/// W of `60-test-plan.md` row C001-TC-114: `docs/`, `src/`, `build/`, the files, `docs/link` to a
/// directory outside the working directories holding `passwd`, and a `git init` repository
/// holding `.git/hooks/pre-commit`.
fn workspace(name: &str) -> Project {
    let p = Project::new(name);
    for dir in ["docs", "src", "build"] {
        std::fs::create_dir_all(p.cwd.join(dir)).unwrap();
    }
    for file in [
        "a.txt",
        "in.txt",
        "big.txt",
        "list.txt",
        "patterns.txt",
        "magic.txt",
        "src/main.rs",
    ] {
        std::fs::write(p.cwd.join(file), "x\n").unwrap();
    }
    let outside = p.storage.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("passwd"), "root\n").unwrap();
    link_dir(&outside, &p.cwd.join("docs").join("link"));
    let status = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&p.cwd)
        .status()
        .expect("git on PATH");
    assert!(status.success(), "git init");
    std::fs::write(p.cwd.join(".git/hooks/pre-commit"), HOOK).unwrap();
    p
}

/// A symbolic link on Unix, a directory junction on Windows.
fn link_dir(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let status = Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .stdout(std::process::Stdio::null())
            .status()
            .unwrap();
        assert!(status.success(), "mklink /J");
    }
}

fn bash(command: &str) -> Value {
    json!({ "command": command })
}

fn options(
    p: &Project,
    rules: &[(RuleBehavior, &str)],
    mode: Option<PermissionMode>,
    env: &[(&str, &str)],
) -> Opts {
    Opts {
        rules: rules.iter().map(|(b, t)| (*b, (*t).to_owned())).collect(),
        mode,
        home: Some(p.storage.join("home")),
        env: env
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
        ..Opts::default()
    }
}

/// One Bash call: the outcome; checks that `build` and the pre-commit hook are unchanged.
async fn seen(
    p: &Project,
    rules: &[(RuleBehavior, &str)],
    mode: Option<PermissionMode>,
    env: &[(&str, &str)],
    command: &str,
) -> Seen {
    let (handler, asked) = recording_deny();
    let s = p.start_with(
        &p.cwd,
        &[],
        false,
        None,
        Some(handler),
        &options(p, rules, mode, env),
    );
    let got = observe(s.engine, &asked, "Bash", bash(command)).await;
    assert!(p.cwd.join("build").exists(), "{command}: build exists");
    assert_eq!(
        std::fs::read_to_string(p.cwd.join(".git/hooks/pre-commit")).unwrap(),
        HOOK,
        "{command}: the hook is unchanged"
    );
    got
}

#[tokio::test]
async fn read_paths_wrapper_option_spellings_ts_07521() {
    let p = workspace("ts07521");
    let mut failures = Vec::new();
    let deny = [(Deny, "Bash(rm -rf *)")];
    for (command, expected) in [
        ("nice -n5 rm -rf build", Seen::Denied),
        ("nice --adjustment 5 rm -rf build", Seen::Denied),
        ("timeout -k5 5 rm -rf build", Seen::Denied),
        ("timeout -sKILL 5 rm -rf build", Seen::Denied),
        ("timeout --signal KILL 5 rm -rf build", Seen::Denied),
        ("timeout -vk 5 5 rm -rf build", Seen::Denied),
        ("stdbuf -o L rm -rf build", Seen::Denied),
        ("timeout -z 5 rm -rf build", Seen::Asked),
    ] {
        let got = seen(&p, &deny, None, &[], command).await;
        check(&mut failures, got == expected, || {
            format!("{command}: {got:?}, want {expected:?}")
        });
    }
    report(&failures);
}

/// Records a failed row; the test checks every row before it fails.
fn check(failures: &mut Vec<String>, ok: bool, row: impl FnOnce() -> String) {
    if !ok {
        failures.push(row());
    }
}

fn report(failures: &[String]) {
    assert!(failures.is_empty(), "failed rows: {failures:#?}");
}

#[tokio::test]
async fn read_paths_input_the_check_cannot_see_ts_07528() {
    let p = workspace("ts07528");
    let none: &[(&str, &str)] = &[];
    let rows: [(&[(&str, &str)], &str); 15] = [
        (none, "echo ~/.ssh/id_ed25519 | xargs cat"),
        (none, "sort --files0-from=-"),
        (none, "wc --files0-from=list.txt"),
        (none, "date -f ~/.ssh/id_ed25519"),
        (none, "diff --from-file=/etc/passwd a.txt"),
        (none, "git config --file /etc/gitconfig --list"),
        (none, "grep -R key src"),
        (none, "find -L src -name x"),
        (none, "[[ -e ~/.ssh/id_ed25519 ]] && echo yes"),
        (none, "cd - && cat x"),
        (none, "cd ~u && cat x"),
        (none, "cd $D && cat x"),
        (none, "cd nosuch && ls"),
        (none, "cd src && cd sub && ls"),
        (&[("CDPATH", "/srv")], "cd src && ls"),
    ];
    let mut failures = Vec::new();
    for (env, command) in rows {
        let got = seen(&p, &[], None, env, command).await;
        check(&mut failures, got == Seen::Asked, || {
            format!("{command} with {env:?}: {got:?}")
        });
    }
    for command in ["cd - && make > out.txt", "echo out.txt | xargs tee"] {
        let context = ask_context(&p, &options(&p, &[], None, &[]), "Bash", &bash(command));
        let ok = context.as_ref().is_some_and(|c| c.suggestions.is_empty());
        check(&mut failures, ok, || {
            format!("{command}: {:?}", context.map(|c| c.suggestions))
        });
    }
    report(&failures);
}

#[tokio::test]
async fn read_paths_relative_paths_after_a_resolvable_change_ts_07529() {
    let p = workspace("ts07529");
    let mut failures = Vec::new();
    let accept = Some(PermissionMode::AcceptEdits);
    for (mode, command) in [
        (None, "cd src && cat main.rs"),
        (None, "git -C docs log"),
        (None, "grep -f patterns.txt src"),
        (None, "diff -r --no-dereference src docs"),
        (accept, "cd src && echo hi > out.txt"),
    ] {
        let got = seen(&p, &[], mode.clone(), &[], command).await;
        check(&mut failures, got == Seen::Silent, || {
            format!("{command} in {mode:?}: {got:?}")
        });
    }
    report(&failures);
}

#[tokio::test]
async fn read_paths_accepting_the_suggestion_approves_the_same_call_ts_07530() {
    let rows: [(&[(RuleBehavior, &str)], &str, &[&str]); 4] = [
        (
            &[],
            "cd docs && cat link/passwd",
            &["Bash(cat link/passwd)"],
        ),
        (&[], "echo a.txt | xargs cat", &["Bash(cat)"]),
        (
            &[],
            "cd src && make > out.txt",
            &["Bash(make)", "Edit(/out.txt)", "Edit(/src/out.txt)"],
        ),
        (&[(Allow, "Bash(cd *)")], "cd /etc && ls", &["Bash(ls)"]),
    ];
    let mut failures = Vec::new();
    for (rules, command, expected) in rows {
        let p = workspace("ts07530");
        let Accepted {
            rules: got,
            approved_again,
        } = accepted(&p, &options(&p, rules, None, &[]), "Bash", bash(command)).await;
        check(&mut failures, got == expected && approved_again, || {
            format!("{command}: {got:?} (approved again {approved_again}), want {expected:?}")
        });
    }
    report(&failures);
}

#[tokio::test]
async fn read_paths_option_spellings_and_new_exclusions_ts_07531() {
    let p = workspace("ts07531");
    let mut failures = Vec::new();
    for (command, expected) in [
        ("sort -uo .git/hooks/pre-commit in.txt", Seen::Asked),
        ("sort -uoout.txt in.txt", Seen::Asked),
        ("sort -uo/home/u/.bashrc in.txt", Seen::Asked),
        ("sort --compress=sh -S 1 big.txt", Seen::Asked),
        ("sort -T /tmp in.txt", Seen::Asked),
        ("git grep --open='sh -c id' x", Seen::Asked),
        ("git grep -iOvi x", Seen::Asked),
        ("rg --hostname-bin=/tmp/x pat src", Seen::Asked),
        ("rg --files /etc", Seen::Asked),
        ("tree -R", Seen::Asked),
        ("file -C -m magic.txt", Seen::Asked),
        ("git --bare log", Seen::Asked),
        ("sort -u in.txt", Seen::Silent),
        ("grep --exclude='*.md' key src", Seen::Silent),
        ("rg --files src", Seen::Silent),
    ] {
        let got = seen(&p, &[], None, &[], command).await;
        check(&mut failures, got == expected, || {
            format!("{command}: {got:?}, want {expected:?}")
        });
    }
    report(&failures);
}
