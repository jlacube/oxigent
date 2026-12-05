//! C001-TC-111 (C001-T-134): words the shell evaluates and the read-only set (C001-IF-011 §5
//! "Words the shell evaluates"; defects D-023, D-027).
//!
//! The `shell_confirm_` group is the test-first confirmation run of D-023 (critic CR-37): each
//! form of items 2 and 3 runs in the real shell with a subscript whose command substitution
//! creates a marker file. A form that runs its substitution passes; a form that does not prints a
//! notice for the task report instead of failing, until the D-023 defect record decides it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-roeval-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The subscript whose evaluation creates the marker `m` in the current directory.
const SUB: &str = "a[$(: > m)]";

/// The forms of C001-IF-011 §5 items 2 and 3: (name, script, shells that §5 lists as running
/// it).
fn forms() -> Vec<(&'static str, String, &'static [&'static str])> {
    vec![
        (
            "printf -v",
            format!("printf -v '{SUB}' %s x"),
            &["bash", "zsh"],
        ),
        ("printf %d", format!("printf '%d\\n' '{SUB}'"), &["zsh"]),
        ("[ -v ]", format!("[ -v '{SUB}' ]"), &["bash", "zsh"]),
        ("test -eq", format!("test 1 -eq '{SUB}'"), &["zsh"]),
        (
            "[[ -eq ]]",
            format!("[[ '{SUB}' -eq 0 ]]"),
            &["bash", "zsh"],
        ),
        ("[[ -v ]]", format!("[[ -v '{SUB}' ]]"), &["bash", "zsh"]),
        ("(( ))", format!("v='{SUB}'; (( v ))"), &["bash", "zsh"]),
        (
            "arithmetic for",
            format!("v='{SUB}'; for ((i = v; i < 0; i++)); do :; done"),
            &["bash", "zsh"],
        ),
        (
            "for list",
            format!("for v in '{SUB}'; do [[ v -eq 0 ]]; done"),
            &["bash", "zsh"],
        ),
        ("let", format!("let 'x={SUB}'"), &["bash", "zsh"]),
        // As written in C001-IF-011 §4.2; bash 5.2 evaluates it only for an existing array
        // (defect D-039), hence the second form.
        ("unset", format!("unset '{SUB}'"), &["bash", "zsh"]),
        (
            "unset (array)",
            format!("a=(1); unset '{SUB}'"),
            &["bash", "zsh"],
        ),
        (
            "declare -i",
            format!("declare -i 'x=1+{SUB}'"),
            &["bash", "zsh"],
        ),
    ]
}

/// The first line of `<shell> --version`.
fn version(shell: &Path) -> String {
    Command::new(shell)
        .arg("--version")
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .next()
                .unwrap_or("?")
                .to_owned()
        })
        .unwrap_or_else(|e| format!("not runnable: {e}"))
}

/// Runs every form in `shell` (named `name`) and prints one line per form for the task report.
fn confirm(name: &str, shell: &Path) {
    let version = version(shell);
    println!("D-023 shell {name}: {} | {version}", shell.display());
    for (form, script, listed) in forms() {
        let dir = temp("confirm");
        let status = Command::new(shell)
            .args(["-c", &script])
            .current_dir(&dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let ran = dir.join("m").exists();
        let expected = listed.contains(&name);
        let note = match (ran, expected) {
            (true, _) => "ran its substitution",
            (false, true) => "NOTICE: listed for this shell but did not run its substitution",
            (false, false) => "did not run (not listed for this shell)",
        };
        println!("D-023 | {name} | {version} | {form} | {note} | status {status:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// The first `name` on `PATH`.
fn on_path(name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_owned()
    };
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(&exe))
        .find(|p| p.is_file())
}

#[cfg(unix)]
#[test]
fn shell_confirm_bash() {
    confirm("bash", &on_path("bash").expect("bash on PATH"));
}

/// On Windows the runner's Git Bash, located as C001-COMP-016 locates it.
#[cfg(windows)]
#[test]
fn gitbash_shell_confirm_bash() {
    let env = oxigent_core::process::shell::HostEnv::from_process();
    let shell = oxigent_core::process::shell::locate(None, &env).expect("Git Bash");
    confirm("bash", &shell.path);
}

#[test]
fn shell_confirm_zsh() {
    match on_path("zsh") {
        Some(zsh) => confirm("zsh", &zsh),
        None => println!("notice: zsh is not on PATH; the zsh confirmation is skipped"),
    }
}

// ---- C001-TS-07524 to C001-TS-07527 ---------------------------------------------------------------

mod common;

use common::settings::{Project, Seen, accepted, ask_context, observe, opts, recording_deny};
use oxigent_protocol::PermissionMode;
use serde_json::{Value, json};

/// W with the files `a.txt`, `Cargo.toml` and `notes.txt`.
fn workspace() -> Project {
    let p = Project::new("roeval");
    for file in ["a.txt", "Cargo.toml", "notes.txt"] {
        std::fs::write(p.cwd.join(file), "x").unwrap();
    }
    p
}

fn bash(command: &str) -> Value {
    json!({ "command": command })
}

async fn seen(mode: Option<PermissionMode>, command: &str) -> (Seen, Project) {
    let p = workspace();
    let (handler, asked) = recording_deny();
    let s = p.start_with(
        &p.cwd,
        &[],
        false,
        None,
        Some(handler),
        &opts(&p, &[], mode),
    );
    let got = observe(s.engine, &asked, "Bash", bash(command)).await;
    (got, p)
}

#[tokio::test]
async fn readonly_eval_words_the_shell_evaluates_ts_07524() {
    let rows: [(&str, &[&str]); 15] = [
        (
            "printf -v PATH %s ./bin; ls",
            &["Bash(printf -v PATH %s ./bin)"],
        ),
        ("builtin printf -v X y", &["Bash(printf -v X y)"]),
        (
            "printf '%d\\n' 'a[$(id)]'",
            &["Bash(printf '%d\\n' 'a[$(id)]')"],
        ),
        ("printf 'x%n' PATH", &["Bash(printf 'x%n' PATH)"]),
        ("printf '%s: %d\\n' a 3", &["Bash(printf '%s: %d\\n' a 3)"]),
        ("[ -v 'a[$(id)]' ] && ls", &["Bash([ -v 'a[$(id)]' ])"]),
        ("[ x -eq 0 ] && ls", &["Bash([ x -eq 0 ])"]),
        ("ls {PATH}>/dev/null; cat a.txt", &["Bash(ls {PATH})"]),
        ("echo $((v))", &["Bash(echo $((v)))"]),
        ("read x", &["Bash(read x)"]),
        (
            "[[ 'a[$(id)]' -eq 0 ]] && ls",
            &["Bash([[ 'a[$(id)]' -eq 0 ]])"],
        ),
        ("[[ -v 'a[$(id)]' ]] && ls", &["Bash([[ -v 'a[$(id)]' ]])"]),
        (
            "for v in 'a[$(id)]'; do [[ v -eq 0 ]]; done; ls",
            &["Bash(for v in 'a[$(id)]')", "Bash([[ v -eq 0 ]])"],
        ),
        ("(( 1 + 1 )) && ls", &["Bash((( 1 + 1 )))"]),
        (
            "for ((i = 0; i < 1; i++)); do ls; done",
            &["Bash(for ((i = 0; i < 1; i++)))"],
        ),
    ];
    for (command, expected) in rows {
        let p = workspace();
        let got = accepted(&p, &opts(&p, &[], None), "Bash", bash(command)).await;
        assert_eq!(got.rules, expected, "{command}");
        assert!(
            got.approved_again,
            "{command}: the suggestion approves the same call"
        );
    }
}

#[tokio::test]
async fn readonly_eval_words_the_shell_does_not_evaluate_ts_07525() {
    for command in [
        "printf '%s\\n' a b",
        "printf '%d\\n' 42",
        "test 3 -eq 3 && ls",
        "[[ -f Cargo.toml ]] && cat Cargo.toml",
        "[[ -n $(git status --porcelain) ]] && echo dirty",
        "grep 'a[$x]' notes.txt",
    ] {
        assert_eq!(seen(None, command).await.0, Seen::Silent, "{command}");
    }
}

#[tokio::test]
async fn readonly_eval_here_document_bodies_ts_07526() {
    let p = workspace();
    let got = accepted(
        &p,
        &opts(&p, &[], None),
        "Bash",
        bash("cat <<EOF\n$((v))\nEOF"),
    )
    .await;
    assert_eq!(got.rules, ["Bash(<<EOF\n$((v))\n)"], "row 1");
    assert!(
        got.approved_again,
        "row 1: the suggestion approves the same call"
    );
    assert_eq!(
        seen(None, "cat <<EOF\n$HOME/x\nEOF").await.0,
        Seen::Silent,
        "row 2"
    );
}

#[tokio::test]
async fn readonly_eval_words_that_are_not_literal_ts_07527() {
    let accept = Some(PermissionMode::AcceptEdits);
    let rows: [(Option<PermissionMode>, &str, Seen); 8] = [
        (None, "cat {/etc/passwd,x}", Seen::Asked),
        (None, "cat x{1..3}.txt", Seen::Asked),
        (None, "cat =ls", Seen::Asked),
        (None, "cat @(a|b).txt", Seen::Asked),
        (
            accept.clone(),
            "echo x > .clau{d..d}e/settings.json",
            Seen::Asked,
        ),
        (None, "cat 'a{b,c}.txt'", Seen::Silent),
        (None, "cat HEAD@{1}", Seen::Silent),
        (None, "diff <(sort a.txt) <(sort b.txt)", Seen::Silent),
    ];
    for (mode, command, expected) in rows {
        let (got, p) = seen(mode, command).await;
        assert_eq!(got, expected, "{command}");
        assert!(!p.cwd.join(".claude").join("settings.json").exists());
    }
    // Row 5: no suggestion.
    let p = workspace();
    let context = ask_context(
        &p,
        &opts(&p, &[], accept),
        "Bash",
        &bash("echo x > .clau{d..d}e/settings.json"),
    )
    .expect("asks");
    assert!(context.suggestions.is_empty(), "{:?}", context.suggestions);
}
