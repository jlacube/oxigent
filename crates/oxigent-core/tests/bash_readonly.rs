//! C001-TC-038, module level (C001-T-040): the read-only command set and its exclusions
//! (C001-IF-011 §5), the network commands kept out (§7) and redirection targets and `tee`
//! operands as file accesses (§4.6), per example row of C001-TS-0744 to C001-TS-0747. Runs no
//! acceptance scenario: C001-T-120 adds the scenarios as written, with the stub Bash tool, to
//! this file.
//!
//! Membership of path operands is checked here with a textual stand-in for the working-directory
//! check of C001-T-041: primary working directory `/work/proj`, home `/home/u`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use oxigent_core::permission::bash::matcher::{all_approved, restriction_matches};
use oxigent_core::permission::bash::readonly::{is_network_git, read_only_operands};
use oxigent_core::permission::bash::redirect::{Access, FileAccess, file_accesses};
use oxigent_core::permission::bash::{Analysis, SubCommand, analyse};

/// `/work/proj`-relative textual resolution of an operand, `~` mapped to `/home/u`.
fn resolve(operand: &str) -> String {
    let joined = if let Some(rest) = operand.strip_prefix('~') {
        format!("/home/u{rest}")
    } else if operand.starts_with('/') {
        operand.to_owned()
    } else {
        format!("/work/proj/{operand}")
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in joined.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    format!("/{}", parts.join("/"))
}

fn inside(operand: &str) -> bool {
    let path = resolve(operand);
    path == "/work/proj" || path.starts_with("/work/proj/")
}

fn read_only(sub: &SubCommand) -> bool {
    read_only_operands(sub).is_some_and(|paths| paths.iter().all(|p| inside(p)))
}

fn subs(command: &str) -> Vec<SubCommand> {
    match analyse(command) {
        Analysis::Parsed(subs) => subs,
        Analysis::Unparseable => panic!("{command:?} parses"),
    }
}

/// Whether the whole command runs silently with no rules: every subcommand read-only.
fn silent(command: &str) -> bool {
    all_approved(&analyse(command), read_only)
}

#[test]
fn bash_readonly_built_in_read_only_commands_ts_0744() {
    for command in [
        "ls -la",
        "cat README.md",
        "git status",
        "pwd && ls src | wc -l",
    ] {
        assert!(silent(command), "{command}");
    }
    // An ask rule on a read-only command still asks: the rule is checked before the set.
    let command = "cat README.md";
    assert!(restriction_matches(
        &analyse(command),
        command,
        &[Some("cat *")]
    ));
}

#[test]
fn bash_readonly_exclusions_ts_0745() {
    for command in [
        "find . -name '*.tmp' -delete",
        "find . -exec rm {} +",
        "cat /etc/passwd",
        "cat src/../../other/secret.txt",
        "ls ~/.oxigent",
        "PATH=/tmp ls",
        "IFS=/ ls",
    ] {
        assert!(!silent(command), "{command}");
    }
    if cfg!(windows) {
        assert!(!silent(r"cat \\server\share\a.txt"));
        assert!(!silent("cat //server/share/a.txt"));
    }
    // 10 000 characters run silently, 10 001 do not.
    let at_limit = format!("echo {}", "a".repeat(10_000 - 5));
    assert_eq!(at_limit.len(), 10_000);
    assert!(silent(&at_limit));
    let over = format!("echo {}", "a".repeat(10_001 - 5));
    assert!(!silent(&over));
}

#[test]
fn bash_readonly_table_rows_and_their_excluded_options() {
    let rows: [(&str, bool); 44] = [
        ("head -n 5 src/a.rs", true),
        ("tail -f log.txt", true),
        ("stat . && du -sh src", true),
        ("realpath ../proj/src", true),
        ("diff a b", true),
        ("tree -L 2 src", true),
        ("tree -o out.txt", false),
        ("sort data.txt", true),
        ("sort -o out.txt data.txt", false),
        ("sort --output=out.txt data.txt", false),
        ("sort --compress-program=gzip data.txt", false),
        ("uniq in.txt", true),
        ("uniq in.txt out.txt", false),
        ("cut -d , -f 1 data.csv", true),
        ("tr a-z A-Z", true),
        ("grep -rn TODO src", true),
        ("grep TODO /etc/hosts", false),
        ("grep -e /etc/x src", true),
        ("grep -f /etc/patterns src", false),
        ("rg TODO src", true),
        ("rg --pre cat TODO", false),
        ("rg -z TODO", false),
        ("rg --search-zip TODO", false),
        ("find src -name '*.rs'", true),
        ("find /etc -name x", false),
        ("find . -fprint out", false),
        ("cd src", true),
        ("cd /tmp", false),
        (
            "echo hi; printf x; pwd; true; false; test -f a; [ -f a ]",
            true,
        ),
        ("which git; type ls; whoami; id; uname -a", true),
        ("date", true),
        ("date -s 2020-01-01", false),
        ("date --set=2020-01-01", false),
        ("git log --oneline -5", true),
        ("git -C src status", true),
        ("git -C /tmp status", false),
        ("git -c core.pager=x log", false),
        ("git --git-dir=/x status", false),
        ("git diff --output=x.patch", false),
        ("git diff --ext-diff", false),
        ("git grep -O vim TODO", false),
        ("git show /etc/passwd", false),
        ("command -v git", false),
        ("rm -rf build", false),
    ];
    for (command, expected) in rows {
        assert_eq!(silent(command), expected, "{command}");
    }
}

#[test]
fn bash_readonly_git_subcommand_forms() {
    let rows: [(&str, bool); 30] = [
        ("git reflog", true),
        ("git reflog show", true),
        ("git reflog expire --all", false),
        ("git branch", true),
        ("git branch -a -v", true),
        ("git branch --show-current", true),
        ("git branch --contains HEAD", true),
        ("git branch --list 'feat/*'", true),
        ("git branch new-feature", false),
        ("git branch -d old", false),
        ("git tag", true),
        ("git tag -l 'v*'", true),
        ("git tag -n5", true),
        ("git tag v1.0", false),
        ("git remote", true),
        ("git remote -v", true),
        ("git remote add o url", false),
        ("git config --get user.name", true),
        ("git config --list", true),
        ("git config -l", true),
        ("git config user.name x", false),
        ("git config --unset user.name", false),
        ("git stash list", true),
        ("git stash show", true),
        ("git stash", false),
        ("git stash pop", false),
        ("git worktree list", true),
        ("git worktree add x", false),
        ("git commit -m x", false),
        ("git checkout main", false),
    ];
    for (command, expected) in rows {
        assert_eq!(silent(command), expected, "{command}");
    }
}

#[test]
fn bash_readonly_network_commands_are_never_read_only_ts_0746() {
    for command in [
        "git fetch",
        "git pull",
        "git ls-remote origin",
        "git remote update",
        "git submodule update --remote",
        "curl -I https://example.com/",
        "git push origin main",
        "git clone https://example.com/r.git",
        "git remote show origin",
        "git remote prune origin",
        "git archive --remote=x HEAD",
        "git send-email x.patch",
    ] {
        assert!(!silent(command), "{command}");
    }
    for (command, network) in [
        ("git fetch", true),
        ("git -C src pull", true),
        ("git remote update", true),
        ("git remote -v", false),
        ("git submodule status", true),
        ("git archive --remote origin HEAD", true),
        ("git archive HEAD", false),
        ("git status", false),
    ] {
        assert_eq!(is_network_git(&subs(command)[0]), network, "{command}");
    }
}

#[test]
fn bash_readonly_redirections_and_tee_are_file_accesses_ts_0747() {
    let path = |p: &str, access| FileAccess::Path {
        path: p.to_owned(),
        access,
    };
    let rows: Vec<(&str, Vec<FileAccess>)> = vec![
        ("echo hi > out.txt", vec![path("out.txt", Access::Write)]),
        (
            "echo hi > /etc/motd",
            vec![path("/etc/motd", Access::Write)],
        ),
        (
            "echo x >> .git/hooks/pre-commit",
            vec![path(".git/hooks/pre-commit", Access::Write)],
        ),
        ("wc -l < .env", vec![path(".env", Access::Read)]),
        (
            "cmd >| f &> g &>> h 2> e 3>> l",
            vec![
                path("f", Access::Write),
                path("g", Access::Write),
                path("h", Access::Write),
                path("e", Access::Write),
                path("l", Access::Write),
            ],
        ),
        ("cmd <> both", vec![path("both", Access::ReadWrite)]),
        (
            "cmd > /dev/null 2>&1 < /dev/stdin",
            vec![path("/dev/stdin", Access::Read)],
        ),
        ("cmd 2> /dev/stderr >/dev/stdout", vec![]),
        ("cat <<EOF\nx\nEOF\n", vec![]),
        ("cat <<< text", vec![]),
        ("diff <(ls a) b", vec![]),
        ("echo x > \"my file\"", vec![path("my file", Access::Write)]),
        (
            "echo x > $OUT",
            vec![FileAccess::Unresolvable {
                target: "$OUT".to_owned(),
            }],
        ),
        (
            "echo x > *.log",
            vec![FileAccess::Unresolvable {
                target: "*.log".to_owned(),
            }],
        ),
    ];
    for (command, expected) in rows {
        let found: Vec<FileAccess> = subs(command).iter().flat_map(file_accesses).collect();
        assert_eq!(found, expected, "{command:?}");
    }
    // `tee` operands are writes; its options are not.
    let tee: Vec<FileAccess> = subs("cat a.txt | tee -a secrets/k.txt other")
        .iter()
        .flat_map(file_accesses)
        .collect();
    assert_eq!(
        tee,
        [
            path("secrets/k.txt", Access::Write),
            path("other", Access::Write)
        ]
    );
    let wrapped: Vec<FileAccess> = subs("nohup tee x").iter().flat_map(file_accesses).collect();
    assert_eq!(wrapped, [path("x", Access::Write)]);
    // A redirection does not take a read-only command out of the set: §4.6 checks the target.
    assert!(silent("echo hi > out.txt"));
}

// ---- C001-T-120: the C001-TC-038 scenarios as written ---------------------------------------------
// The stub Bash tool never starts a shell or a network connection (`60-test-plan.md` §8 rule 3):
// "the recording proxy receives no request" holds whenever the stub did not run.

mod common;

use common::settings::{Project, Seen, seen};
use oxigent_protocol::{PermissionMode, RuleBehavior};

fn project() -> Project {
    let p = Project::new("readonly");
    for dir in ["src", "secrets", ".git/hooks"] {
        std::fs::create_dir_all(p.cwd.join(dir)).unwrap();
    }
    for file in ["README.md", "a.txt", ".env", "src/main.rs"] {
        std::fs::write(p.cwd.join(file), "x").unwrap();
    }
    p
}

async fn run(
    p: &Project,
    rules: &[(RuleBehavior, &str)],
    mode: Option<PermissionMode>,
    command: &str,
    callback: bool,
) -> Seen {
    seen(
        p,
        rules,
        mode,
        "Bash",
        serde_json::json!({"command": command}),
        callback,
    )
    .await
}

#[tokio::test]
async fn bash_readonly_scenario_built_in_read_only_commands_ts_0744() {
    let p = project();
    for (command, rules, expected) in [
        ("ls -la", vec![], Seen::Silent),
        ("cat README.md", vec![], Seen::Silent),
        ("git status", vec![], Seen::Silent),
        ("pwd && ls src | wc -l", vec![], Seen::Silent),
        (
            "cat README.md",
            vec![(RuleBehavior::Ask, "Bash(cat *)")],
            Seen::Asked,
        ),
    ] {
        assert_eq!(
            run(&p, &rules, None, command, true).await,
            expected,
            "{command}"
        );
    }
}

#[tokio::test]
async fn bash_readonly_scenario_exclusions_ts_0745() {
    let p = project();
    let mut rows: Vec<(String, Seen)> = [
        "find . -name '*.tmp' -delete",
        "find . -exec rm {} +",
        "cat /etc/passwd",
        "cat src/../../other/secret.txt",
        "ls ~/.oxigent",
        "PATH=/tmp ls",
    ]
    .iter()
    .map(|c| ((*c).to_owned(), Seen::Asked))
    .collect();
    if cfg!(windows) {
        rows.push((r"cat \\server\share\a.txt".to_owned(), Seen::Asked));
    }
    // "echo" and its arguments: 10 001 characters asked, 10 000 silent (C001-IF-011 §5).
    rows.push((format!("echo {}", "a".repeat(10_001 - 5)), Seen::Asked));
    rows.push((format!("echo {}", "a".repeat(10_000 - 5)), Seen::Silent));
    for (command, expected) in rows {
        let shown: String = command.chars().take(40).collect();
        assert_eq!(
            run(&p, &[], None, &command, true).await,
            expected,
            "{shown}"
        );
    }
}

#[tokio::test]
async fn bash_readonly_scenario_network_commands_need_approval_ts_0746() {
    let p = project();
    for command in [
        "git fetch",
        "git pull",
        "git ls-remote origin",
        "git remote update",
        "git submodule update --remote",
        "curl -I https://example.com/",
    ] {
        assert_eq!(
            run(&p, &[], None, command, false).await,
            Seen::Denied,
            "{command}"
        );
    }
}

#[tokio::test]
async fn bash_readonly_scenario_stricter_of_command_and_file_decision_ts_0747() {
    let p = project();
    let accept = Some(PermissionMode::AcceptEdits);
    for (mode, rules, command, expected) in [
        (accept.clone(), vec![], "echo hi > out.txt", Seen::Silent),
        (None, vec![], "echo hi > out.txt", Seen::Asked),
        (accept.clone(), vec![], "echo hi > /etc/motd", Seen::Asked),
        (
            accept.clone(),
            vec![],
            "echo x >> .git/hooks/pre-commit",
            Seen::Asked,
        ),
        (
            accept.clone(),
            vec![(RuleBehavior::Deny, "Edit(/secrets/**)")],
            "cat a.txt | tee secrets/k.txt",
            Seen::Denied,
        ),
        (
            None,
            vec![(RuleBehavior::Deny, "Read(/.env)")],
            "wc -l < .env",
            Seen::Denied,
        ),
    ] {
        assert_eq!(
            run(&p, &rules, mode.clone(), command, true).await,
            expected,
            "{mode:?} {command}"
        );
    }
}
