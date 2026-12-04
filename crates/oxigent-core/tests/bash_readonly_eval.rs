//! C001-TC-111 (C001-T-134): words the shell evaluates and the read-only set (C001-IF-011 §5
//! "Words the shell evaluates"; defects D-023, D-027).
//!
//! The `shell_confirm_` group is the test-first confirmation run of D-023 (critic CR-37): each
//! form of items 2 and 3 runs in the real shell with a subscript whose command substitution
//! creates a marker file. A form that runs its substitution passes; a form that does not prints a
//! notice for the task report instead of failing, until the D-023 defect record decides it.
#![allow(clippy::unwrap_used, clippy::panic)] // test code (C001-T-018)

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
