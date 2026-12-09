//! C001-T-093: C001-NFR-007 owner-only modes (C001-TC-095; C001-TS-0837, C001-TS-0911).
//!
//! One scripted session, run under umask 0022, creates every own file kind under a storage
//! directory that does not exist yet: it trusts and remembers the project (trust record), saves
//! one `user` and one `local` permission update (user settings file, saved-permission file), and
//! runs a Bash call whose output is large enough to be spilled (transcript, spilled tool output).
//! The test then walks the storage directory: every file must have mode 0600 and every directory
//! mode 0700.
//!
//! The umask is set for certain by running the session in a child: this test binary again,
//! started through `sh -c 'umask 022; exec …'` and selected by an environment variable. On
//! Windows the files inherit the access control list of the user profile and no mode check
//! applies (C001-NFR-007 Environment), so there the child runs directly and the walk checks only
//! that every file kind was created. The report goes to `target/nfr-reports/modes-report/`
//! (C001-DOD-022).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use futures_util::StreamExt;
use oxigent::{
    PermissionDecision, PermissionRule, PermissionUpdate, PermissionUpdateKind, RuleBehavior,
    SettingSource, TrustAnswer, UpdateDestination, query,
};
use oxigent_it::handlers::RecordingPermissionHandler;
use oxigent_it::mock_api::{MockApi, Response};
use serde_json::{Value, json};
use support::{scrubbed, temp_dir, text_response, tool_call};

const CHILD: &str = "OXIGENT_NFR007_CHILD";
const TEST: &str = "nfr007_every_own_file_is_owner_only_under_umask_0022";

const ALL: [SettingSource; 3] = [
    SettingSource::User,
    SettingSource::Project,
    SettingSource::Local,
];

/// The child: the scripted session in `cwd` with the storage directory `storage`.
async fn session(cwd: &Path, storage: &Path) {
    // A sensitive key in the project file, so the trust handler is asked (C001-REQ-0823).
    std::fs::create_dir_all(cwd.join(".claude")).unwrap();
    std::fs::write(
        cwd.join(".claude").join("settings.json"),
        json!({"permissions": {"allow": ["Glob"]}}).to_string(),
    )
    .unwrap();
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_call(
        "msg_b",
        "toolu_b",
        "Bash",
        // It writes, so the callback is asked; its output (about 108 kB) is spilled.
        &json!({"command": "touch made.txt && seq 1 20000"}),
    )));
    api.push(Response::sse(&text_response("msg_d", "done")));
    let rule = |text: &str| PermissionRule::new(text, None).unwrap();
    let updates = vec![
        PermissionUpdate::new(
            PermissionUpdateKind::AddRules {
                behavior: RuleBehavior::Allow,
                rules: vec![rule("WebSearch")],
            },
            UpdateDestination::User,
        ),
        PermissionUpdate::new(
            PermissionUpdateKind::AddRules {
                behavior: RuleBehavior::Allow,
                rules: vec![rule("WebFetch")],
            },
            UpdateDestination::Local,
        ),
    ];
    let handler = RecordingPermissionHandler::new(Ok(PermissionDecision::Allow {
        updated_input: None,
        updates,
    }));
    let options = scrubbed("nfr007")
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .cwd(cwd)
        .storage_dir(storage)
        .persist_session(true)
        .setting_sources(ALL)
        .trust_handler(|_| async { Ok(TrustAnswer::TrustAndRemember) })
        .can_use_tool(handler.clone())
        .build()
        .unwrap();
    let mut stream = query("go".to_owned(), options);
    while let Some(item) = stream.next().await {
        item.unwrap();
    }
    assert_eq!(
        handler.calls().len(),
        1,
        "the callback answered the Bash call"
    );
    println!("\nSESSION DONE");
}

/// Starts the child; on Linux and macOS through `sh` with umask 0022. Returns its output.
fn run_child(cwd: &Path, storage: &Path) -> String {
    let exe = std::env::current_exe().unwrap();
    let test_args = [TEST, "--exact", "--nocapture", "--test-threads=1"];
    let mut command = if cfg!(unix) {
        let mut sh = Command::new("sh");
        sh.arg("-c")
            .arg(r#"umask 022 && echo "UMASK $(umask)" && exec "$0" "$@""#)
            .arg(&exe)
            .args(test_args);
        sh
    } else {
        let mut direct = Command::new(&exe);
        direct.args(test_args);
        direct
    };
    let output = command
        .env(CHILD, format!("{}|{}", cwd.display(), storage.display()))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success() && stdout.contains("SESSION DONE"),
        "child failed: {}\n{stdout}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

/// Every file and directory under `root`, `root` included, sorted.
fn walk(root: &Path) -> Vec<PathBuf> {
    let mut found = vec![root.to_path_buf()];
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                pending.push(path.clone());
            }
            found.push(path);
        }
    }
    found.sort();
    found
}

#[cfg(unix)]
fn mode(path: &Path) -> Option<u32> {
    use std::os::unix::fs::PermissionsExt;
    Some(
        std::fs::symlink_metadata(path)
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
    )
}

#[cfg(not(unix))]
fn mode(_: &Path) -> Option<u32> {
    None
}

/// The file kinds of C001-NFR-007 and the path of each, found under `storage`.
fn kinds(storage: &Path, entries: &[PathBuf]) -> Vec<(&'static str, Option<PathBuf>)> {
    let find = |test: &dyn Fn(&Path) -> bool| entries.iter().find(|p| test(p)).cloned();
    let under = |p: &Path, dir: &str| p.parent().is_some_and(|d| d.ends_with(dir));
    vec![
        (
            "user settings file",
            find(&|p| p == storage.join("settings.json")),
        ),
        ("trust record", find(&|p| p == storage.join("trust.json"))),
        (
            "saved-permission file",
            find(&|p| p.file_name().is_some_and(|n| n == "permissions.json")),
        ),
        (
            "session transcript",
            find(&|p| under(p, "sessions") && p.extension().is_some_and(|e| e == "jsonl")),
        ),
        (
            "spilled tool output",
            find(&|p| p.is_file() && p.components().any(|c| c.as_os_str() == "spill")),
        ),
    ]
}

fn write_report(report: &Value) {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
        PathBuf::from,
    );
    let dir = target.join("nfr-reports").join("modes-report");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("nfr007_modes-{}.json", std::env::consts::OS));
    std::fs::write(&file, serde_json::to_string_pretty(report).unwrap()).unwrap();
    println!("report: {}", file.display());
}

#[tokio::test(flavor = "multi_thread")]
async fn nfr007_every_own_file_is_owner_only_under_umask_0022() {
    if let Ok(spec) = std::env::var(CHILD) {
        let (cwd, storage) = spec.split_once('|').unwrap();
        session(Path::new(cwd), Path::new(storage)).await;
        return;
    }
    let root = temp_dir("nfr007");
    let cwd = root.join("proj");
    std::fs::create_dir_all(&cwd).unwrap();
    // The storage directory does not exist before the session (C001-TS-0837, C001-TS-0911).
    let storage = root.join("home-u").join(".oxigent");
    let stdout = run_child(&cwd, &storage);
    let umask = stdout
        .lines()
        .find_map(|l| l.trim().strip_prefix("UMASK "))
        .map(str::to_owned);
    if cfg!(unix) {
        assert_eq!(umask.as_deref(), Some("0022"), "{stdout}");
    }
    let entries = walk(&storage);
    let kinds = kinds(&storage, &entries);
    for (kind, path) in &kinds {
        assert!(path.is_some(), "no {kind} under {}", storage.display());
    }
    let mut wrong = Vec::new();
    let mut listed = Vec::new();
    for path in &entries {
        let is_dir = path.is_dir();
        let found = mode(path);
        let expected = if is_dir { 0o700 } else { 0o600 };
        if found.is_some_and(|m| m != expected) {
            wrong.push(format!("{} {:o}", path.display(), found.unwrap()));
        }
        listed.push(json!({
            "path": path.strip_prefix(&storage).unwrap().display().to_string().replace('\\', "/"),
            "kind": if is_dir { "directory" } else { "file" },
            "mode": found.map(|m| format!("{m:04o}")),
            "expected": cfg!(unix).then(|| format!("{expected:04o}")),
        }));
    }
    write_report(&json!({
        "nfr": "C001-NFR-007",
        "test_case": "C001-TC-095",
        "scenarios": ["C001-TS-0837", "C001-TS-0911"],
        "platform": std::env::consts::OS,
        "umask": umask,
        "mode_check": if cfg!(unix) { "files 0600, directories 0700" } else {
            "none: the files inherit the access control list of the user profile (C001-NFR-007 Environment)"
        },
        "kinds": kinds.iter().map(|(k, p)| json!({
            "kind": k,
            "path": p.as_ref().map(|p| p.strip_prefix(&storage).unwrap().display().to_string().replace('\\', "/")),
        })).collect::<Vec<_>>(),
        "entries": listed,
        "wrong_modes": wrong,
    }));
    let _ = std::fs::remove_dir_all(&root);
    assert!(wrong.is_empty(), "modes not owner-only: {wrong:#?}");
}
