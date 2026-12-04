//! C001-TC-112 (C001-T-134): redirections of compound commands and function bodies, `>&WORD`,
//! targets the shell does not open as files, and the redirection rows that need the words-only
//! matching text (C001-IF-011 §4.4, §4.6, §9; defects D-019, D-028, D-032, D-037).
//!
//! The stub Bash tool never starts a shell (`60-test-plan.md` §8 rule 3).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::path::{Path, PathBuf};

use common::settings::{Project, Seen, accepted, ask_context, observe, opts, recording_deny};
use oxigent_core::permission::bash::redirect::{Access, FileAccess, file_accesses};
use oxigent_core::permission::bash::{Analysis, analyse};
use oxigent_core::permission::gate::AskReason;
use oxigent_core::permission::path::slash_text;
use oxigent_core::permission::suggest::escape_pattern;
use oxigent_protocol::{
    PermissionMode,
    RuleBehavior::{self, Allow, Deny},
};
use serde_json::{Value, json};

fn bash(command: &str) -> Value {
    json!({ "command": command })
}

/// W with `.git/hooks/pre-commit`, and the runtime's home directory (the shell's `HOME`) with
/// `.ssh/id_ed25519`.
fn workspace() -> Project {
    let p = Project::new("redir");
    let hooks = p.cwd.join(".git").join("hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("pre-commit"), "#!/bin/sh\n").unwrap();
    let ssh = p.storage.join("home").join(".ssh");
    std::fs::create_dir_all(&ssh).unwrap();
    std::fs::write(ssh.join("id_ed25519"), "key").unwrap();
    p
}

async fn seen(
    rules: &[(RuleBehavior, &str)],
    mode: Option<PermissionMode>,
    command: &str,
) -> (Seen, Project) {
    let p = workspace();
    let (handler, asked) = recording_deny();
    let s = p.start_with(
        &p.cwd,
        &[],
        false,
        None,
        Some(handler),
        &opts(&p, rules, mode),
    );
    let got = observe(s.engine, &asked, "Bash", bash(command)).await;
    (got, p)
}

/// The call asks with an empty suggestion list; its decision reason.
fn asks_without_suggestion(
    rules: &[(RuleBehavior, &str)],
    mode: Option<PermissionMode>,
    command: &str,
) -> (AskReason, Project) {
    let p = workspace();
    let context = ask_context(&p, &opts(&p, rules, mode), "Bash", &bash(command))
        .unwrap_or_else(|| panic!("{command}: asks"));
    assert!(
        context.suggestions.is_empty(),
        "{command}: {:?}",
        context.suggestions
    );
    (context.reason, p)
}

#[tokio::test]
async fn redirect_targets_rows_7_to_9_ts_0747() {
    // Row 7: a duplication is no file access.
    assert_eq!(
        seen(&[], None, "echo hi >&2").await.0,
        Seen::Silent,
        "row 7"
    );
    // Row 8: redirections only are no subcommand; the mode approves the write inside W.
    let accept = Some(PermissionMode::AcceptEdits);
    assert_eq!(
        seen(
            &[(Allow, "Bash(make)")],
            accept.clone(),
            "make && > out.txt"
        )
        .await
        .0,
        Seen::Silent,
        "row 8"
    );
    // Row 9: no subcommand at all.
    assert_eq!(
        seen(&[], accept.clone(), "> out.txt").await.0,
        Seen::Asked,
        "row 9"
    );
    asks_without_suggestion(&[], accept, "> out.txt");
}

#[tokio::test]
async fn redirect_targets_compound_and_function_redirections_ts_07534() {
    let accept = Some(PermissionMode::AcceptEdits);
    for command in [
        "{ echo hi; } > .git/hooks/pre-commit",
        "( echo hi ) > .git/hooks/pre-commit",
        "for i in 1; do echo hi; done > .git/hooks/pre-commit",
        "while false; do echo hi; done > .git/hooks/pre-commit",
        "if true; then echo hi; fi > .git/hooks/pre-commit",
        "case x in x) echo hi;; esac > .git/hooks/pre-commit",
        "f() { echo hi; } > .git/hooks/pre-commit",
        "echo hi >&.git/hooks/pre-commit",
    ] {
        let (got, p) = seen(&[], accept.clone(), command).await;
        assert_eq!(got, Seen::Asked, "{command}");
        let hook = p.cwd.join(".git").join("hooks").join("pre-commit");
        assert_eq!(std::fs::read_to_string(&hook).unwrap(), "#!/bin/sh\n");
        let (reason, p) = asks_without_suggestion(&[], accept.clone(), command);
        match reason {
            AskReason::ProtectedPath { path } => assert_eq!(
                path,
                p.cwd.join(".git").join("hooks").join("pre-commit"),
                "{command}"
            ),
            other => panic!("{command}: {other:?}"),
        }
    }
    assert_eq!(
        seen(&[], accept.clone(), "{ echo hi; } > out.txt").await.0,
        Seen::Silent,
        "row 8"
    );
    assert_eq!(
        seen(&[], accept.clone(), "(cat) < ~/.ssh/id_ed25519")
            .await
            .0,
        Seen::Asked,
        "row 9"
    );
    assert_eq!(
        seen(
            &[(Deny, "Read(~/.ssh/**)")],
            accept,
            "(cat) < ~/.ssh/id_ed25519"
        )
        .await
        .0,
        Seen::Denied,
        "row 10"
    );
}

#[tokio::test]
async fn redirect_targets_the_shell_does_not_open_as_files_ts_07535() {
    let accept = Some(PermissionMode::AcceptEdits);
    let rules = [(Allow, "Bash(echo *)"), (Allow, "Bash(cat *)")];
    for command in [
        "echo x > /dev/tcp/example.com/80",
        "echo x >> /dev/udp/127.0.0.1/53",
        "cat < /dev/tcp/example.com/80",
        "echo x >! f",
        "echo x >>! f",
        "echo x &>! f",
    ] {
        let (got, p) = seen(&rules, accept.clone(), command).await;
        assert_eq!(got, Seen::Asked, "{command}");
        assert!(!p.cwd.join("f").exists());
        asks_without_suggestion(&rules, accept.clone(), command);
    }
}

/// The target folder of the C001-TS-07511 rows: under the real `/tmp` on Linux and macOS, a
/// directory directly under `C:\` on Windows, with a name unique to the run; and the target as a
/// Bash word (Git Bash drive form on Windows).
fn real_tmp(name: &str) -> (PathBuf, String) {
    let unique = format!("oxi-{name}-{}", std::process::id());
    if cfg!(windows) {
        let dir = PathBuf::from(format!("C:\\{unique}"));
        std::fs::create_dir_all(&dir).unwrap();
        (dir, format!("/c/{unique}"))
    } else {
        let dir = PathBuf::from("/tmp").join(&unique);
        std::fs::create_dir_all(&dir).unwrap();
        (dir.clone(), dir.to_string_lossy().into_owned())
    }
}

/// `Edit(//<path>)` for the lexical form of `path`, then, where it differs, for its resolved
/// form (macOS `/tmp` is `/private/tmp`).
fn edit_rules(path: &Path) -> Vec<String> {
    let rule = |p: &Path| {
        let text = slash_text(p);
        format!(
            "Edit(//{})",
            escape_pattern(text.strip_prefix('/').unwrap_or(&text))
        )
    };
    let mut out = vec![rule(path)];
    let resolved = std::fs::canonicalize(path.parent().unwrap())
        .unwrap()
        .join(path.file_name().unwrap());
    if slash_text(&resolved) != slash_text(path) && !cfg!(windows) {
        out.push(rule(&resolved));
    }
    out
}

#[tokio::test]
async fn redirect_targets_suggestions_that_need_the_words_only_text_ts_07511() {
    let (dir, word) = real_tmp("ts07511");
    let rows: [(&str, &str); 3] = [
        ("make > {}/x", "Bash(make)"),
        ("FOO=bar make > {}/x", "Bash(FOO=bar make)"),
        ("make >&{}/x", "Bash(make)"),
    ];
    for (template, bash_rule) in rows {
        let command = template.replace("{}", &word);
        let p = workspace();
        let got = accepted(&p, &opts(&p, &[], None), "Bash", bash(&command)).await;
        let mut expected = vec![bash_rule.to_owned()];
        expected.extend(edit_rules(&dir.join("x")));
        assert_eq!(got.rules, expected, "{command}");
        assert!(
            got.approved_again,
            "{command}: the suggestion approves the same call"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn redirect_targets_empty_lists_rows_4_and_5_ts_07512() {
    for command in ["make >&\"$LOG\"", "> out.txt"] {
        assert_eq!(seen(&[], None, command).await.0, Seen::Asked, "{command}");
        asks_without_suggestion(&[], None, command);
    }
}

/// Row 4 of C001-TS-0711 and row 3 of C001-TS-0712 (Q-bypassunresolved-01).
#[tokio::test]
async fn redirect_targets_bypass_mode_rows() {
    let bypass = Some(PermissionMode::BypassPermissions);
    assert_eq!(
        seen(&[], bypass.clone(), "make > $OUT").await.0,
        Seen::Silent,
        "C001-TS-0711 row 4"
    );
    assert_eq!(
        seen(&[(Deny, "Bash(make)")], bypass, "make > $OUT").await.0,
        Seen::Denied,
        "C001-TS-0712 row 3"
    );
}

// ---- Module level -------------------------------------------------------------------------------

/// The file accesses of every subcommand of `command`, as (target, access) texts.
fn accesses(command: &str) -> Vec<String> {
    let Analysis::Parsed(subs) = analyse(command) else {
        panic!("parses: {command}")
    };
    subs.iter()
        .flat_map(file_accesses)
        .map(|a| match a {
            FileAccess::Path { path, access } => format!(
                "{path} {}",
                match access {
                    Access::Read => "read",
                    Access::Write => "write",
                    Access::ReadWrite => "read-write",
                }
            ),
            FileAccess::Unresolvable { target } => format!("unresolvable {target}"),
        })
        .collect()
}

/// The `>&WORD` and `<&WORD` forms of C001-IF-011 §4.6 (defect D-037; written before the fix).
#[test]
fn redirect_targets_duplication_forms_d037() {
    let rows: [(&str, &[&str]); 11] = [
        ("echo hi 2>&1", &[]),
        ("echo hi >&2", &[]),
        ("cat 0<&3", &[]),
        ("echo hi 3>&1-", &[]),
        ("echo hi 2>&-", &[]),
        ("echo hi >&\"1\"", &[]),
        ("echo hi >&out.txt", &["out.txt write"]),
        ("echo hi 2>&out.txt", &["out.txt write"]),
        ("cat <&in.txt", &[]),
        ("echo hi 2>&$FD", &["unresolvable $FD"]),
        ("cat <&$FD", &["unresolvable $FD"]),
    ];
    let mut failed = Vec::new();
    for (command, expected) in rows {
        let got = accesses(command);
        println!("D-037 | {command} | {got:?}");
        if got != expected {
            failed.push(format!("{command}: got {got:?}, want {expected:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// The premise of rows 4 to 6 of C001-TS-07535 (D-032): zsh writes `f` for `echo x >! f`.
#[test]
fn redirect_targets_zsh_clobber_form_writes_the_next_word() {
    let zsh = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|d| d.join("zsh"))
        .find(|p| p.is_file());
    let Some(zsh) = zsh else {
        println!("notice: zsh is not on PATH; the >! check is skipped");
        return;
    };
    let dir = std::env::temp_dir().join(format!("oxi-zsh-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let status = std::process::Command::new(zsh)
        .args(["-f", "-c", "echo x >! f"])
        .current_dir(&dir)
        .status()
        .unwrap();
    assert!(status.success());
    assert!(dir.join("f").exists(), "zsh wrote f");
    let _ = std::fs::remove_dir_all(&dir);
}
