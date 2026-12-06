//! C001-T-086: the trust question of the `oxigent` binary (C001-REQ-1218 to C001-REQ-1220),
//! against the mock Messages API server. Runs "with a terminal" use the `pty` capture mode of
//! C001-T-083 (standard input and standard error on the terminal, standard output captured
//! apart); runs "without a terminal" close standard input and pipe the other two streams.
//!
//! The question names the folder as the SDK passes it (canonical); a check of the folder accepts
//! the path as created or its canonical form (an 8.3 short name on Windows, `/var` under a link on
//! macOS).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use oxigent_core::store::key::{canonical_path, project_dir_blocking};
use oxigent_it::cli::{CliOutput, CliProcess, CliRun, StdinMode, mock_api, oxigent_binary};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::{Value, json};
use support::{text_response, tool_call};

const WAIT: Duration = Duration::from_secs(90);

/// The trust question.
const TRUST: &str = "Trust this folder? [y/N]:";

/// The approval prompt's question.
const ASK: &str = "Allow? [y] once, [n] deny";

fn text(t: &str) -> Response {
    Response::sse(&text_response("msg_t", t))
}

fn bash(n: usize, command: &str) -> Response {
    Response::sse(&tool_call(
        &format!("msg_b{n}"),
        &format!("toolu_{n}"),
        "Bash",
        &json!({"command": command}),
    ))
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// `<home>/repo/.claude/settings.json` holding `settings`.
fn shared(settings: Value) -> impl FnOnce(&Path) + Send + 'static {
    move |home| {
        write(
            &home.join("repo").join(".claude").join("settings.json"),
            &settings.to_string(),
        );
    }
}

fn allow_make() -> Value {
    json!({"permissions": {"allow": ["Bash(make)"]}})
}

/// The trust record under `<home>/.oxigent`.
fn trust_file(home: &Path) -> PathBuf {
    home.join(".oxigent").join("trust.json")
}

/// Writes a trust record holding `dir`.
fn trust(home: &Path, dir: &Path) {
    let entry = json!({"path": canonical_path(dir).unwrap(), "trusted_at": "2026-12-06T00:00:00Z"});
    write(
        &trust_file(home),
        &json!({"version": 1, "entries": [entry]}).to_string(),
    );
}

/// Whether the trust record holds `dir` (its canonical path).
fn trusted(home: &Path, dir: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(trust_file(home)) else {
        return false;
    };
    let record: Value = serde_json::from_str(&text).unwrap();
    let canonical = canonical_path(dir).unwrap();
    record["entries"]
        .as_array()
        .is_some_and(|all| all.iter().any(|e| e["path"] == canonical.as_str()))
}

/// Whether `text` names `dir` in its canonical form.
fn names(text: &str, dir: &Path) -> bool {
    // Only the canonical form (C001-T-137: `<home>` is canonical, so `dir` already is).
    let canonical = canonical_path(dir).unwrap();
    assert_eq!(dir.to_str().unwrap(), canonical, "a canonical folder");
    text.contains(&canonical)
}

/// A run with a terminal in the `pty` capture mode, in a new home or the home of `earlier`,
/// against a fresh mock answering `responses`; `setup` writes files under the home before the
/// start and returns the working directory (`None`: `<home>/repo`); `body` drives the process.
async fn with_terminal<T: Send + 'static>(
    earlier: Option<&CliOutput>,
    responses: Vec<Response>,
    args: &'static [&'static str],
    setup: impl FnOnce(&Path) -> Option<PathBuf> + Send + 'static,
    body: impl FnOnce(&mut CliProcess, &MockApi) -> T + Send + 'static,
) -> (T, CliOutput, Vec<RecordedRequest>) {
    let mock = Arc::new(mock_api().await.unwrap());
    for r in responses {
        mock.push(r);
    }
    let url = mock.base_url();
    let shared = Arc::clone(&mock);
    let cli = match earlier {
        Some(out) => CliRun::in_home_of(oxigent_binary(), out),
        None => CliRun::new(oxigent_binary()),
    };
    let (value, out) = tokio::task::spawn_blocking(move || {
        let mut cli = cli;
        if let Some(dir) = setup(cli.home()) {
            cli = cli.current_dir(dir);
        }
        let mut process = cli
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args(args)
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        let value = body(&mut process, &shared);
        if process.try_wait().unwrap().is_none() {
            let _ = process.close_stdin();
        }
        (value, process.wait(WAIT).unwrap())
    })
    .await
    .unwrap();
    (value, out, mock.requests())
}

/// A run without a terminal, in a new home or the home of `earlier`.
async fn without_terminal(
    earlier: Option<&CliOutput>,
    responses: Vec<Response>,
    args: &'static [&'static str],
    setup: impl FnOnce(CliRun) -> CliRun + Send + 'static,
) -> (CliOutput, Vec<RecordedRequest>) {
    let mock = mock_api().await.unwrap();
    for r in responses {
        mock.push(r);
    }
    let url = mock.base_url();
    let cli = match earlier {
        Some(out) => CliRun::in_home_of(oxigent_binary(), out),
        None => CliRun::new(oxigent_binary()),
    };
    let out = tokio::task::spawn_blocking(move || {
        setup(cli.base_url(&url).args(args).stdin(StdinMode::Closed))
            .run(WAIT)
            .unwrap()
    })
    .await
    .unwrap();
    (out, mock.requests())
}

/// Waits for the trust question; returns the request count when it appeared; answers `answer`.
fn answer_trust(p: &mut CliProcess, mock: &MockApi, answer: &str) -> usize {
    p.wait_for_stderr(TRUST, WAIT).unwrap();
    let seen = mock.requests().len();
    p.type_line(answer).unwrap();
    seen
}

/// The text of the tool result of `tool_use_id` in the last request.
fn tool_result_text(requests: &[RecordedRequest], tool_use_id: &str) -> String {
    requests.last().unwrap().body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
        .find(|c| c["type"] == "tool_result" && c["tool_use_id"] == tool_use_id)
        .map(|c| c["content"].to_string())
        .unwrap_or_else(|| panic!("no tool result {tool_use_id}"))
}

/// The `warning: ` lines of standard error.
fn warnings(out: &CliOutput) -> Vec<&str> {
    out.stderr
        .lines()
        .filter(|l| l.starts_with("warning: "))
        .collect()
}

fn repo_of(out: &CliOutput) -> PathBuf {
    out.home().join("repo")
}

// C001-TS-1241 to C001-TS-1243, C001-TS-1297: when the question is asked.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1241_trust_question_for_each_sensitive_key() {
    let rows = [
        json!({"permissions": {"allow": ["Bash(make)"]}}),
        json!({"permissions": {"defaultMode": "acceptEdits"}}),
        json!({"permissions": {"additionalDirectories": ["/tmp"]}}),
        json!({"env": {"FOO": "bar"}}),
        json!({"apiKeyHelper": "echo k"}),
    ];
    let mut failed = Vec::new();
    for settings in rows {
        let label = settings.to_string();
        let (at_question, out, _) = with_terminal(
            None,
            vec![text("Hello.")],
            &["Say hello"],
            move |home| {
                shared(settings)(home);
                None
            },
            |p, mock| answer_trust(p, mock, "n"),
        )
        .await;
        if at_question != 0 || !names(&out.terminal, &repo_of(&out)) {
            failed.push(format!("{label}: {at_question} request(s): {out:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1242_no_question_without_a_sensitive_key() {
    let ((), out, requests) = with_terminal(
        None,
        vec![text("Hello.")],
        &["Say hello"],
        |home| {
            shared(json!({"model": "test-model-200k"}))(home);
            None
        },
        |p, _| {
            p.wait_for_stdout("Hello.", WAIT).unwrap();
        },
    )
    .await;
    assert!(!out.terminal.contains(TRUST), "{out:?}");
    assert_eq!(requests.len(), 1, "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1243_no_question_for_a_folder_already_in_the_trust_record() {
    let ((), out, _) = with_terminal(
        None,
        vec![text("Hello.")],
        &["Say hello"],
        |home| {
            shared(allow_make())(home);
            trust(home, &home.join("repo"));
            None
        },
        |p, _| {
            p.wait_for_stdout("Hello.", WAIT).unwrap();
        },
    )
    .await;
    assert!(!out.terminal.contains(TRUST), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1297_a_sensitive_key_in_the_local_file_alone_raises_the_question() {
    let (at_question, out, _) = with_terminal(
        None,
        vec![text("Hello.")],
        &["Say hello"],
        |home| {
            write(
                &home
                    .join("repo")
                    .join(".claude")
                    .join("settings.local.json"),
                &json!({"env": {"FOO": "bar"}}).to_string(),
            );
            None
        },
        |p, mock| answer_trust(p, mock, "n"),
    )
    .await;
    assert_eq!(at_question, 0, "{out:?}");
    assert!(names(&out.terminal, &repo_of(&out)), "{out:?}");
}

// C001-TS-1244, C001-TS-1246: trust answered yes.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1244_trust_answered_yes() {
    let (_, first, _) = with_terminal(
        None,
        vec![text("Hello.")],
        &["Say hello"],
        |home| {
            shared(allow_make())(home);
            None
        },
        |p, mock| answer_trust(p, mock, "y"),
    )
    .await;
    assert!(trusted(first.home(), &repo_of(&first)), "{first:?}");
    let ((), second, requests) = with_terminal(
        Some(&first),
        vec![bash(1, "make"), text("Done.")],
        &["Run make", "--output-format", "json"],
        |_| None,
        |p, _| {
            p.wait_for_stdout("Done.", WAIT).unwrap();
        },
    )
    .await;
    assert!(
        !second.terminal.contains(TRUST) && !second.terminal.contains(ASK),
        "{second:?}"
    );
    let result: Value = serde_json::from_str(second.stdout.trim()).unwrap();
    assert_eq!(result["permission_denials"], json!([]), "{result}");
    assert!(
        !tool_result_text(&requests, "toolu_1").contains("no terminal"),
        "{requests:?}"
    );
}

/// "Linux and macOS runners": a symbolic link needs a privilege on Windows.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1246_the_record_holds_the_canonical_path_for_a_folder_reached_through_a_link()
{
    let (_, first, _) = with_terminal(
        None,
        vec![text("Hello.")],
        &["Say hello"],
        |home| {
            shared(allow_make())(home);
            let link = home.join("link");
            std::os::unix::fs::symlink(home.join("repo"), &link).unwrap();
            Some(link)
        },
        |p, mock| answer_trust(p, mock, "y"),
    )
    .await;
    let record = std::fs::read_to_string(trust_file(first.home())).unwrap();
    assert!(trusted(first.home(), &repo_of(&first)), "{record}");
    assert!(!record.contains("/link"), "{record}");
    let ((), second, _) = with_terminal(
        Some(&first),
        vec![text("Hello.")],
        &["Say hello"],
        |_| None,
        |p, _| {
            p.wait_for_stdout("Hello.", WAIT).unwrap();
        },
    )
    .await;
    assert!(!second.terminal.contains(TRUST), "{second:?}");
}

// C001-TS-1247 to C001-TS-1249, C001-TS-1300, C001-TS-1319: unattended runs.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1247_sensitive_keys_are_withheld_in_an_unattended_run() {
    let (out, requests) = without_terminal(
        None,
        vec![bash(1, "make"), text("Done.")],
        &["Run make"],
        |cli| {
            shared(allow_make())(cli.home());
            cli
        },
    )
    .await;
    assert!(!out.stderr.contains(TRUST), "{out:?}");
    assert!(
        warnings(&out)
            .iter()
            .any(|w| w.contains("permissions.allow")),
        "{out:?}"
    );
    assert!(
        tool_result_text(&requests, "toolu_1").contains("no terminal is available for approval"),
        "{requests:?}"
    );
    assert!(!trust_file(out.home()).exists(), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1248_a_later_run_with_a_terminal_asks_the_question() {
    let (earlier, _) = without_terminal(None, vec![text("Hello.")], &["Say hello"], |cli| {
        shared(allow_make())(cli.home());
        cli
    })
    .await;
    assert!(
        warnings(&earlier)
            .iter()
            .any(|w| w.contains("permissions.allow")),
        "{earlier:?}"
    );
    let (_, out, _) = with_terminal(
        Some(&earlier),
        vec![text("Hello.")],
        &["Say hello"],
        |_| None,
        |p, mock| answer_trust(p, mock, "n"),
    )
    .await;
    assert!(names(&out.terminal, &repo_of(&out)), "{out:?}");
}

/// A server that accepts connections and counts them, answering none.
async fn connection_counter() -> (SocketAddr, Arc<AtomicUsize>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&count);
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            seen.fetch_add(1, Ordering::SeqCst);
            drop(socket);
        }
    });
    (addr, count)
}

/// "No connection is made to 127.0.0.1:9": the test-connector table routes that address to a
/// local server that counts accepted connections (Q-connectorrecords-02).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1249_a_committed_env_key_cannot_redirect_api_traffic_in_ci() {
    let (counter, count) = connection_counter().await;
    let mock = mock_api().await.unwrap();
    mock.push(text("Hello."));
    let url = mock.base_url();
    let address = mock.address().to_string();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        shared(json!({"env": {"ANTHROPIC_BASE_URL": "http://127.0.0.1:9/evil"}}))(cli.home());
        let table =
            json!({"routes": {address.clone(): address, "127.0.0.1:9": counter.to_string()}});
        cli.base_url(&url)
            .test_connector(&table.to_string())
            .arg("Say hello")
            .stdin(StdinMode::Closed)
            .run(WAIT)
            .unwrap()
    })
    .await
    .unwrap();
    assert_eq!(mock.requests().len(), 1, "{out:?}");
    assert_eq!(
        count.load(Ordering::SeqCst),
        0,
        "connections to 127.0.0.1:9"
    );
    assert!(warnings(&out).iter().any(|w| w.contains("env")), "{out:?}");
    assert!(!out.stderr.contains("127.0.0.1:9/evil"), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1300_a_sensitive_key_in_the_local_file_alone_is_withheld_without_a_terminal()
{
    let (out, requests) = without_terminal(
        None,
        vec![bash(1, "make"), text("Done.")],
        &["Run make"],
        |cli| {
            write(
                &cli.home()
                    .join("repo")
                    .join(".claude")
                    .join("settings.local.json"),
                &allow_make().to_string(),
            );
            cli
        },
    )
    .await;
    assert!(!out.stderr.contains(TRUST), "{out:?}");
    assert!(
        warnings(&out)
            .iter()
            .any(|w| w.contains("permissions.allow")),
        "{out:?}"
    );
    assert!(
        tool_result_text(&requests, "toolu_1").contains("no terminal is available for approval"),
        "{requests:?}"
    );
    assert!(!trust_file(out.home()).exists(), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1319_a_folder_trusted_earlier_keeps_its_sensitive_keys_in_an_unattended_run()
{
    let (out, requests) = without_terminal(
        None,
        vec![bash(1, "make"), text("Done.")],
        &["Run make", "--output-format", "json"],
        |cli| {
            let home = cli.home().to_path_buf();
            shared(allow_make())(&home);
            trust(&home, &home.join("repo"));
            cli
        },
    )
    .await;
    assert_eq!(requests.len(), 2, "{out:?}");
    let result = tool_result_text(&requests, "toolu_1");
    assert!(!result.contains("no terminal"), "{result}");
    let json: Value = serde_json::from_str(out.stdout.trim()).unwrap();
    assert_eq!(json["permission_denials"], json!([]), "{json}");
    assert!(!out.stderr.contains(TRUST), "{out:?}");
    assert!(
        !warnings(&out)
            .iter()
            .any(|w| w.contains("permissions.allow")),
        "{out:?}"
    );
    let entry = json!({"path": canonical_path(&repo_of(&out)).unwrap(), "trusted_at": "2026-12-06T00:00:00Z"});
    let before = json!({"version": 1, "entries": [entry]}).to_string();
    assert_eq!(
        std::fs::read_to_string(trust_file(out.home())).unwrap(),
        before
    );
}

// C001-TS-1298, C001-TS-1299: refusals.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1298_the_question_is_asked_at_most_once_per_run() {
    let ((), out, _) = with_terminal(
        None,
        vec![text("R1"), text("R2")],
        &[],
        |home| {
            shared(allow_make())(home);
            None
        },
        |p, mock| {
            // The question comes at the session start, before the input prompt.
            answer_trust(p, mock, "n");
            p.type_line("First").unwrap();
            p.wait_for_stdout("R1\n", WAIT).unwrap();
            p.type_line("Second").unwrap();
            p.wait_for_stdout("R2\n", WAIT).unwrap();
        },
    )
    .await;
    assert_eq!(out.terminal.matches(TRUST).count(), 1, "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_1299_a_refusal_is_not_remembered_and_the_next_run_asks_again() {
    let rows: [(&str, Option<&str>); 3] = [
        ("the choice not trusted", Some("n")),
        ("an empty line", Some("")),
        ("end of input on the terminal", None),
    ];
    let mut failed = Vec::new();
    for (label, answer) in rows {
        let (prompted, first, _) = with_terminal(
            None,
            vec![bash(1, "make"), text("Done.")],
            &["Run make"],
            |home| {
                shared(allow_make())(home);
                None
            },
            move |p, _| {
                p.wait_for_stderr(TRUST, WAIT).unwrap();
                match answer {
                    Some(line) => {
                        p.type_line(line).unwrap();
                        let prompted = p.wait_for_stderr(ASK, WAIT).is_ok();
                        p.type_line("n").unwrap();
                        prompted
                    }
                    // End of input answers both the trust question and the approval prompt.
                    None => {
                        p.close_stdin().unwrap();
                        p.wait_for_stderr(ASK, WAIT).is_ok()
                    }
                }
            },
        )
        .await;
        let remembered = trusted(first.home(), &repo_of(&first));
        let (asked_again, _, _) = with_terminal(
            Some(&first),
            vec![text("Hello.")],
            &["Say hello"],
            |_| None,
            |p, _| {
                let asked = p.wait_for_stderr(TRUST, WAIT).is_ok();
                p.type_line("n").unwrap();
                asked
            },
        )
        .await;
        if !prompted || remembered || !asked_again {
            failed.push(format!(
                "{label}: prompt {prompted}, remembered {remembered}, asked again {asked_again}: {first:?}"
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

// C001-TS-0823: a full CLI session leaves the `.claude` folders untouched.

/// Every file under `dir` with its bytes, sorted by path.
fn snapshot(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(snapshot(&path));
        } else {
            let bytes = std::fs::read(&path).unwrap();
            found.push((path, bytes));
        }
    }
    found.sort();
    found
}

/// Sets `dir` and everything in it read-only, or writable again.
fn set_readonly(dir: &Path, on: bool) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            set_readonly(&path, on);
        }
        let mut permissions = std::fs::metadata(&path).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)] // undoes the fixture's read-only flag
        permissions.set_readonly(on);
        std::fs::set_permissions(&path, permissions).unwrap();
    }
    let mut permissions = std::fs::metadata(dir).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(on);
    std::fs::set_permissions(dir, permissions).unwrap();
}

/// The test setup of CAP-12: the home is the run's temporary home and the working directory
/// `<home>/repo`. The `.claude` folders are read-only fixtures (D-048: local updates only).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_trust_ts_0823_a_full_cli_session_leaves_claude_folders_untouched() {
    let ((project, user), out, _) = with_terminal(
        None,
        vec![
            bash(1, "touch a"),
            text("One done."),
            bash(2, "touch b"),
            text("Two done."),
            bash(3, "touch c"),
            text("Three done."),
        ],
        &[],
        |home| {
            let project = home.join("repo").join(".claude");
            write(
                &project.join("settings.json"),
                &json!({"env": {"FOO": "bar"}}).to_string(),
            );
            write(&project.join("settings.local.json"), "{}");
            write(&home.join(".claude").join("CLAUDE.md"), "user notes");
            set_readonly(&project, true);
            set_readonly(&home.join(".claude"), true);
            None
        },
        |p, mock| {
            let snapshots = (
                snapshot(&p.home().join("repo").join(".claude")),
                snapshot(&p.home().join(".claude")),
            );
            // The question comes at the session start, before the input prompt.
            answer_trust(p, mock, "y");
            p.type_line("One").unwrap();
            for done in ["One done.", "Two done.", "Three done."] {
                p.wait_for_stderr(ASK, WAIT).unwrap();
                p.type_line("a").unwrap();
                p.wait_for_stdout(done, WAIT).unwrap();
                match done {
                    "One done." => p.type_line("Two").unwrap(),
                    "Two done." => p.type_line("Three").unwrap(),
                    _ => {}
                }
            }
            snapshots
        },
    )
    .await;
    let home = out.home();
    let (project_after, user_after) = (
        snapshot(&home.join("repo").join(".claude")),
        snapshot(&home.join(".claude")),
    );
    set_readonly(&home.join("repo").join(".claude"), false);
    set_readonly(&home.join(".claude"), false);
    assert_eq!(project_after, project, "{out:?}");
    assert_eq!(user_after, user, "{out:?}");
    let storage = home.join(".oxigent");
    let dir = project_dir_blocking(&storage, &canonical_path(&home.join("repo")).unwrap()).unwrap();
    let saved = std::fs::read_to_string(dir.join("permissions.json")).unwrap();
    for rule in ["Bash(touch a)", "Bash(touch b)", "Bash(touch c)"] {
        assert!(saved.contains(rule), "{rule}: {saved}");
    }
}
