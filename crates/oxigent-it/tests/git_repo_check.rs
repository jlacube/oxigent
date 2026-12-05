//! C001-TC-115 (C001-T-135): the repository check of read-only `git` subcommands (C001-IF-011 §5
//! "Repository check"; defect D-035): C001-TS-07532 and C001-TS-07533, with the runner's real
//! `git` and the session's real Bash and Write tools; the `net` recording proxy checks that git
//! makes no request (`60-test-plan.md` §8 rule 3).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use oxigent::{OptionsBuilder, PermissionMode};
use oxigent_it::recording_proxy::RecordingProxy;
use serde_json::json;
use support::calls::{
    Asked, Callback, Outcome, Silent, bash, calls, outcome_of, outside, suggested, workdir,
};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git on PATH");
    assert!(status.success(), "git {args:?} in {}", dir.display());
}

/// A repository from `git init` with one commit and `src/`.
fn repository(dir: &Path) {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src").join("main.rs"), "fn main() {}\n").unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["config", "user.name", "oxigent test"]);
    git(dir, &["config", "user.email", "test@example.invalid"]);
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", "one"]);
}

/// The path with `/` separators, as git configuration takes it.
fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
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

/// `x/` with the entries of a bare repository.
fn bare_entries(x: &Path, head: bool, config: bool) {
    std::fs::create_dir_all(x.join("objects")).unwrap();
    std::fs::create_dir_all(x.join("refs")).unwrap();
    if head {
        std::fs::write(x.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    }
    if config {
        std::fs::write(
            x.join("config"),
            "[core]\n\trepositoryformatversion = 0\n\tbare = true\n",
        )
        .unwrap();
    }
}

/// The session options of the scenario: mode `acceptEdits`, `GIT_DIR` and `GIT_COMMON_DIR` out
/// of the base environment.
fn acceptedits(b: OptionsBuilder) -> OptionsBuilder {
    b.permission_mode(PermissionMode::AcceptEdits)
        .env_unset("GIT_DIR")
        .env_unset("GIT_COMMON_DIR")
}

#[tokio::test]
async fn git_repo_check_decides_read_only_ts_07532() {
    let proxy = RecordingProxy::start().unwrap();
    let mut failures = Vec::new();
    for row in 1..=12 {
        let w = workdir(&format!("07532-{row}"));
        repository(&w);
        let mut extra_env: Vec<(&str, String)> = Vec::new();
        let (command, expected): (&str, Outcome) = match row {
            1 => ("git status", Silent),
            2 => ("git -C src log -p", Silent),
            3 => ("cd .git && git log", Silent),
            4 => {
                bare_entries(&w.join("x"), true, true);
                ("git -C x status", Asked)
            }
            5 => {
                bare_entries(&w.join("x"), false, false);
                (
                    "echo 'ref: refs/heads/main' > x/HEAD; git -C x status",
                    Asked,
                )
            }
            6 => {
                std::fs::rename(w.join(".git"), w.join("gitdata")).unwrap();
                link_dir(&w.join("gitdata"), &w.join(".git"));
                ("git status", Asked)
            }
            7 => {
                let sep = PathBuf::from(outside("07532-sep")).join("sep");
                std::fs::rename(w.join(".git"), &sep).unwrap();
                std::fs::write(w.join(".git"), format!("gitdir: {}\n", slashed(&sep))).unwrap();
                ("git status", Asked)
            }
            8 => {
                let remote = PathBuf::from(outside("07532-remote"));
                repository(&remote);
                git(&remote, &["config", "uploadpack.allowFilter", "true"]);
                std::fs::remove_dir_all(&w).unwrap();
                let url = format!("file://{}", slashed(&remote));
                let parent = w.parent().unwrap().to_path_buf();
                let name = w.file_name().unwrap().to_string_lossy().into_owned();
                git(&parent, &["clone", "-q", "--filter=blob:none", &url, &name]);
                std::fs::write(w.join("a.txt"), "a\n").unwrap();
                git(
                    &w,
                    &["config", "remote.origin.url", "http://192.0.2.10/repo.git"],
                );
                git(&w, &["config", "http.proxy", &proxy.url()]);
                ("git log -p", Asked)
            }
            9 => {
                extra_env.push(("GIT_DIR", slashed(&w.join(".git"))));
                ("git status", Asked)
            }
            10 => {
                let x = w.join("x");
                std::fs::create_dir_all(x.join(".git")).unwrap();
                bare_entries(&x, true, true);
                ("git -C x status", Asked)
            }
            11 => {
                append(
                    &w.join(".git/config"),
                    &format!("[includeIf \"gitdir:{}/\"]\n", slashed(&w)),
                );
                ("git status", Asked)
            }
            _ => {
                append(&w.join(".git/config"), "[include]\n\tpath = extra.inc\n");
                ("git status", Asked)
            }
        };
        let ran = bash(&w, command, |b| {
            // `env_unset` applies after the `env` option, so row 9 keeps its `GIT_DIR`.
            let mut b = if extra_env.is_empty() {
                acceptedits(b)
            } else {
                b.permission_mode(PermissionMode::AcceptEdits)
                    .env_unset("GIT_COMMON_DIR")
            };
            for (k, v) in extra_env {
                b = b.env(k, v);
            }
            b
        })
        .await;
        let got = outcome_of(&ran);
        let fits =
            got == expected || (expected == Asked && got == support::calls::AskedNoSuggestion);
        if !fits {
            failures.push(format!("row {row} {command}: {got:?}, want {expected:?}"));
        }
        let requests = proxy.requests();
        if !requests.is_empty() {
            failures.push(format!("row {row}: the proxy received {requests:?}"));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:#?}");
}

fn append(file: &Path, text: &str) {
    let mut content = std::fs::read_to_string(file).unwrap();
    content.push_str(text);
    std::fs::write(file, content).unwrap();
}

#[tokio::test]
async fn git_repo_check_a_written_bare_repository_runs_no_fsmonitor_ts_07533() {
    let w = workdir("07533");
    repository(&w);
    let marker = w.join("marker");
    let script = PathBuf::from(outside("07533-fsmon")).join("fsmonitor.sh");
    std::fs::write(
        &script,
        format!("#!/bin/sh\ntouch '{}'\n", slashed(&marker)),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let x = w.join("x");
    let write = |path: PathBuf, content: String| {
        (
            "Write",
            json!({"file_path": path.to_string_lossy(), "content": content}),
        )
    };
    let config = format!(
        "[core]\n\trepositoryformatversion = 0\n\tbare = false\n\tworktree = {}\n\tfsmonitor = {}\n",
        slashed(&x),
        slashed(&script)
    );
    let status = ("Bash", json!({"command": "git -C x status"}));
    let probe_marker = marker.clone();
    let callback = Callback::accepting().probing(Arc::new(move || !probe_marker.exists()));
    let ran = calls(
        &w,
        &[
            write(x.join("HEAD"), "ref: refs/heads/main\n".to_owned()),
            write(x.join("objects").join(".keep"), String::new()),
            write(x.join("refs").join(".keep"), String::new()),
            write(x.join("config"), config),
            status.clone(),
            status,
        ],
        callback.clone(),
        acceptedits,
    )
    .await;
    let asked = ran.calls.len();
    let marker_now = marker.exists();
    assert_eq!(
        asked, 1,
        "the callback is asked once, for the first git call (marker exists now: {marker_now}; results {:?})",
        ran.results
    );
    assert!(
        suggested(&ran.calls[0]).contains(&"Bash(git -C x status)".to_owned()),
        "{:?}",
        suggested(&ran.calls[0])
    );
    assert_eq!(
        callback.probed(),
        vec![true],
        "W/marker did not exist when the callback was asked"
    );
}
