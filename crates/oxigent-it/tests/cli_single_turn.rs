//! C001-TC-080 (C001-T-079): the single-turn run of the `oxigent` binary, its text output, the
//! settings layers and the app's environment variables, against the mock Messages API server
//! without a terminal on standard input.
//!
//! Later tasks extend this file (D-042; handoff "C001-T-079 scenarios built by later tasks"):
//! C001-T-081 adds C001-TS-1203 and the `json` denial-list runs of C001-TS-1209 and C001-TS-1210;
//! C001-T-084 adds C001-TS-1205 and C001-TS-1208; C001-T-087 adds C001-TS-1211, C001-TS-1292 and
//! the start-up warning step of C001-TS-1306. C001-TS-1322 and C001-TS-1323 check the connector
//! fact through the proxy request count (Q-connectorrecords-01).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use oxigent_core::prompt::system;
use oxigent_core::store::key::{canonical_path, project_dir_blocking};
use oxigent_it::cli::{CliOutput, CliRun, StdinMode, oxigent_binary};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use oxigent_it::recording_proxy::RecordingProxy;
use serde_json::{Value, json};
use support::{text_response, tool_call, tool_calls};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const WAIT: Duration = Duration::from_secs(90);

/// One run of the binary: its output, the requests the mock received, and its home.
struct Run {
    out: CliOutput,
    requests: Vec<RecordedRequest>,
}

impl Run {
    fn home(&self) -> &Path {
        self.out.home()
    }
}

/// Runs the binary against a fresh mock server answering `responses` in order. `setup` writes
/// files under the temporary home before the start; `configure` adds arguments and variables.
async fn run(
    responses: Vec<String>,
    setup: impl FnOnce(&Path) + Send + 'static,
    configure: impl FnOnce(CliRun, &str) -> CliRun + Send + 'static,
) -> Run {
    let mock = MockApi::start().await.unwrap();
    for r in &responses {
        mock.push(Response::sse(r));
    }
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        setup(cli.home());
        configure(cli.stdin(StdinMode::Closed), &url).run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    Run {
        out,
        requests: mock.requests(),
    }
}

/// `configure` for a run with the mock as base URL and these arguments.
fn args(list: &[&str]) -> impl FnOnce(CliRun, &str) -> CliRun + Send + 'static {
    let list: Vec<String> = list.iter().map(|a| (*a).to_owned()).collect();
    move |cli, url| cli.base_url(url).args(list)
}

fn no_setup(_: &Path) {}

/// A labelled row whose setup writes files under the home.
type SetupRow = (&'static str, fn(&Path));

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn allow(rule: &str) -> String {
    json!({"permissions": {"allow": [rule]}}).to_string()
}

/// The user settings file under `<home>/.oxigent`.
fn user_settings(home: &Path) -> PathBuf {
    home.join(".oxigent").join("settings.json")
}

/// Adds `dir` to the trust record under `<home>/.oxigent` (C001-IF-008).
fn trust(home: &Path, dir: &Path) {
    let entry = json!({"path": canonical_path(dir).unwrap(), "trusted_at": "2026-12-05T00:00:00Z"});
    write(
        &home.join(".oxigent").join("trust.json"),
        &json!({"version": 1, "entries": [entry]}).to_string(),
    );
}

/// The saved-permission file of `dir` (C001-IF-010 §1, §3).
fn saved_permissions(home: &Path, dir: &Path) -> PathBuf {
    let project =
        project_dir_blocking(&home.join(".oxigent"), &canonical_path(dir).unwrap()).unwrap();
    project.join("permissions.json")
}

/// The text of the last user message of a request (a string or text blocks).
fn last_user_text(request: &RecordedRequest) -> String {
    let messages = request.body["messages"].as_array().unwrap();
    let last = messages.iter().rev().find(|m| m["role"] == "user").unwrap();
    match &last["content"] {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join(""),
        other => panic!("{other}"),
    }
}

/// The tool result blocks of the last request, by tool-use ID.
fn tool_results(requests: &[RecordedRequest]) -> Vec<Value> {
    let last = requests.last().expect("a request");
    last.body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
        .filter(|c| c["type"] == "tool_result")
        .collect()
}

/// The text of a tool result block.
fn result_text(block: &Value) -> String {
    match &block["content"] {
        Value::String(s) => s.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|p| p["text"].as_str())
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

fn is_error(block: &Value) -> bool {
    block["is_error"] == true
}

fn system_of(request: &RecordedRequest) -> String {
    match &request.body["system"] {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join(""),
        other => panic!("no system prompt: {other}"),
    }
}

fn bash(command: &str) -> String {
    tool_call("msg_1", "toolu_1", "Bash", &json!({"command": command}))
}

fn done() -> String {
    text_response("msg_2", "Done.")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1201_one_shot_prompt() {
    let r = run(
        vec![text_response("msg_1", "Hello.")],
        no_setup,
        args(&["Say hello"]),
    )
    .await;
    assert_eq!(r.requests.len(), 1, "{:?}", r.out);
    assert_eq!(last_user_text(&r.requests[0]), "Say hello");
    assert_eq!(r.out.exit.code, Some(0), "{:?}", r.out);
    assert_eq!(r.out.stdout, "Hello.\n");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1202_one_shot_prompt_with_a_tool_call() {
    let r = run(
        vec![
            tool_call(
                "msg_1",
                "toolu_1",
                "Read",
                &json!({"file_path": "notes.txt"}),
            ),
            text_response("msg_2", "Done."),
        ],
        |home| write(&home.join("repo").join("notes.txt"), "buy milk"),
        args(&["Read notes.txt", "--allowed-tools", "Read"]),
    )
    .await;
    assert_eq!(r.requests.len(), 2, "{:?}", r.out);
    let results = tool_results(&r.requests);
    assert!(
        results.iter().any(|b| result_text(b).contains("buy milk")),
        "{results:?}"
    );
    assert_eq!(r.out.exit.code, Some(0), "{:?}", r.out);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1204_default_format_is_text() {
    let r = run(
        vec![text_response("msg_1", "Hello.")],
        no_setup,
        args(&["Say hello"]),
    )
    .await;
    assert_eq!(r.out.stdout, "Hello.\n", "{:?}", r.out);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1206_multi_line_result_text_is_written_unchanged() {
    let r = run(
        vec![text_response("msg_1", "line 1\nline 2  ")],
        no_setup,
        args(&["Two lines please", "--output-format", "text"]),
    )
    .await;
    assert_eq!(r.out.stdout, "line 1\nline 2  \n", "{:?}", r.out);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1207_preset_prompt_in_a_one_shot_run() {
    let r = run(
        vec![text_response("msg_1", "Hello.")],
        no_setup,
        args(&["Say hello"]),
    )
    .await;
    let system = system_of(&r.requests[0]);
    assert!(system.starts_with(system::preset_text()), "{system}");
    let (_, block) = system.rsplit_once("\n\n").unwrap();
    assert!(
        block.starts_with("<environment>") && block.ends_with("</environment>"),
        "{block}"
    );
    // The block states the directory as the process runs in it, which on Windows may hold 8.3
    // short names (the runner's temporary directory); compare the canonical forms.
    let stated = block
        .lines()
        .find_map(|l| l.strip_prefix("Working directory: "))
        .unwrap_or_else(|| panic!("no working directory line: {block}"));
    let repo = canonical_path(&r.home().join("repo")).unwrap();
    assert_eq!(canonical_path(Path::new(stated)).unwrap(), repo, "{block}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1209_an_allow_rule_from_each_app_layer_applies() {
    let rows: [SetupRow; 4] = [
        ("user settings file", |home| {
            write(&user_settings(home), &allow("Bash(touch hi.txt)"));
        }),
        ("local project file, trusted", |home| {
            let repo = home.join("repo");
            write(
                &repo.join(".claude").join("settings.local.json"),
                &allow("Bash(touch hi.txt)"),
            );
            trust(home, &repo);
        }),
        ("saved-permission file", |home| {
            let file = saved_permissions(home, &home.join("repo"));
            write(&file, &allow("Bash(touch hi.txt)"));
        }),
        ("shared project file, trusted", |home| {
            let repo = home.join("repo");
            write(
                &repo.join(".claude").join("settings.json"),
                &allow("Bash(touch hi.txt)"),
            );
            trust(home, &repo);
        }),
    ];
    let mut failed = Vec::new();
    for (label, setup) in rows {
        let r = run(
            vec![bash("touch hi.txt"), done()],
            setup,
            args(&["Make hi.txt in the shell", "--output-format", "json"]),
        )
        .await;
        let results = tool_results(&r.requests);
        let made = r.home().join("repo").join("hi.txt").is_file();
        // The result lists no permission denial (C001-T-081, Q-clidenials-01).
        let denials = json_result(&r.out)["permission_denials"].clone();
        if !made
            || results.iter().any(is_error)
            || r.out.exit.code != Some(0)
            || denials != json!([])
        {
            failed.push(format!(
                "{label}: hi.txt made {made}, denials {denials}, results {results:?}\n{:?}",
                r.out
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

/// The one `json` result record of a run, validated against C001-IF-005.
fn json_result(out: &CliOutput) -> Value {
    let lines: Vec<&str> = out.stdout.lines().collect();
    assert_eq!(lines.len(), 1, "{out:?}");
    let record: Value = serde_json::from_str(lines[0]).unwrap();
    oxigent_it::schema::Schemas::published()
        .unwrap()
        .validate("cli-json-result.schema.json", &record)
        .unwrap_or_else(|v| panic!("{v:?}\n{record}"));
    record
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1210_claude_codes_user_settings_file_is_not_loaded() {
    let r = run(
        vec![bash("touch hi.txt"), done()],
        |home| {
            write(
                &home.join(".claude").join("settings.json"),
                &allow("Bash(touch hi.txt)"),
            )
        },
        args(&["Make hi.txt in the shell", "--output-format", "json"]),
    )
    .await;
    assert!(
        !r.home().join("repo").join("hi.txt").exists(),
        "{:?}",
        r.out
    );
    let results = tool_results(&r.requests);
    assert_eq!(results.len(), 1, "{results:?}");
    assert!(
        is_error(&results[0]),
        "the Bash call is denied: {results:?}"
    );
    // The result lists one permission denial for "Bash" (C001-T-081, Q-clidenials-01).
    let denials = json_result(&r.out)["permission_denials"].clone();
    let denials = denials.as_array().unwrap();
    assert_eq!(denials.len(), 1, "{denials:?}");
    assert_eq!(denials[0]["tool_name"], "Bash", "{denials:?}");
}

/// C001-TS-1203: two one-shot runs in the same folder at the same time (C001-T-081).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1203_two_one_shot_runs_in_the_same_folder_at_the_same_time() {
    let mock = MockApi::start().await.unwrap();
    for _ in 0..2 {
        mock.push(Response::sse(&text_response("msg_1", "OK")));
    }
    let url = mock.base_url();
    let (first, second) = tokio::task::spawn_blocking(move || {
        let a = CliRun::new(oxigent_binary());
        let repo = a.home().join("repo");
        // Both runs share one home and one folder: the second run uses the first one's home.
        let home = a.home().to_path_buf();
        let start = |cli: CliRun, prompt: &str| {
            cli.base_url(&url)
                .env("HOME", &home)
                .env("USERPROFILE", &home)
                .current_dir(&repo)
                .args([prompt, "--output-format", "json"])
                .stdin(StdinMode::Closed)
                .spawn()
                .unwrap()
        };
        let p1 = start(a, "First");
        let p2 = start(CliRun::new(oxigent_binary()), "Second");
        (p1.wait(WAIT).unwrap(), p2.wait(WAIT).unwrap())
    })
    .await
    .unwrap();
    assert_eq!(first.exit.code, Some(0), "{first:?}");
    assert_eq!(second.exit.code, Some(0), "{second:?}");
    let (a, b) = (json_result(&first), json_result(&second));
    assert_ne!(a["session_id"], b["session_id"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1212_no_credential_source_available() {
    let r = run(vec![], no_setup, |cli, url| {
        cli.env("ANTHROPIC_BASE_URL", url).arg("Say hello")
    })
    .await;
    for name in ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "apiKeyHelper"] {
        assert!(r.out.stderr.contains(name), "{name}: {:?}", r.out);
    }
    assert_ne!(r.out.exit.code, Some(0), "{:?}", r.out);
    assert!(r.requests.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1213_a_key_helper_in_an_untrusted_project_file_is_no_credential_source() {
    let r = run(
        vec![],
        |home| {
            write(
                &home.join("repo").join(".claude").join("settings.json"),
                &json!({"apiKeyHelper": "echo k"}).to_string(),
            );
        },
        |cli, url| cli.env("ANTHROPIC_BASE_URL", url).arg("Say hello"),
    )
    .await;
    for name in ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "apiKeyHelper"] {
        assert!(r.out.stderr.contains(name), "{name}: {:?}", r.out);
    }
    assert!(r.requests.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_0811_cli_run_applies_user_project_and_local_layers() {
    let calls = tool_calls(
        "msg_1",
        &[
            ("toolu_u", "Bash", json!({"command": "make user"})),
            ("toolu_p", "Bash", json!({"command": "make project"})),
            ("toolu_l", "Bash", json!({"command": "make local"})),
        ],
        "tool_use",
    );
    let r = run(
        vec![calls, done()],
        |home| {
            let repo = home.join("repo");
            trust(home, &repo);
            write(&user_settings(home), &allow("Bash(make user)"));
            write(
                &repo.join(".claude").join("settings.json"),
                &allow("Bash(make project)"),
            );
            write(
                &repo.join(".claude").join("settings.local.json"),
                &allow("Bash(make local)"),
            );
        },
        args(&["Run the three builds"]),
    )
    .await;
    let results = tool_results(&r.requests);
    assert_eq!(results.len(), 3, "{results:?}\n{:?}", r.out);
    // A call that ran carries the command's own outcome; a denied one carries the denial text.
    for block in &results {
        assert!(
            !result_text(block).to_lowercase().contains("permission"),
            "the call ran without a permission prompt: {block}"
        );
    }
}

/// C001-TS-1307 (unix): the variable has no effect outside Windows.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1307_the_variable_is_ignored_on_linux_or_macos() {
    let r = run(vec![bash("echo ok"), done()], no_setup, |cli, url| {
        cli.base_url(url)
            .env("OXIGENT_GIT_BASH_PATH", "/nope/bash.exe")
            .args(["Say ok", "--allowed-tools", "Bash"])
    })
    .await;
    let results = tool_results(&r.requests);
    assert_eq!(result_text(&results[0]).trim(), "ok", "{results:?}");
}

#[cfg(windows)]
mod windows {
    use super::*;

    fn program_files() -> PathBuf {
        PathBuf::from(
            std::env::var_os("ProgramFiles").unwrap_or_else(|| r"C:\Program Files".into()),
        )
    }

    fn walk(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                out.extend(walk(&path));
            } else {
                out.push(path);
            }
        }
        out
    }

    /// A portable Git for Windows in its own directory P: the parts of the installed one that
    /// `bin\bash.exe` and `cygpath` need (as in `oxigent-core/tests/shell_location.rs`).
    fn portable_git(p: &Path) {
        let src = program_files().join("Git");
        for dir in ["bin", "cmd", "usr/bin", "mingw64/bin", "etc"] {
            std::fs::create_dir_all(p.join(dir)).unwrap();
        }
        std::fs::copy(src.join("bin/bash.exe"), p.join("bin/bash.exe")).unwrap();
        std::fs::copy(src.join("cmd/git.exe"), p.join("cmd/git.exe")).unwrap();
        let mingw_git = src.join("mingw64/bin/git.exe");
        if mingw_git.exists() {
            std::fs::copy(&mingw_git, p.join("mingw64/bin/git.exe")).unwrap();
        }
        for entry in std::fs::read_dir(src.join("usr/bin")).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().to_lowercase();
            if name.ends_with(".dll")
                || ["bash.exe", "cygpath.exe", "uname.exe"].contains(&name.as_str())
            {
                std::fs::copy(&path, p.join("usr/bin").join(&name)).unwrap();
            }
        }
        for entry in walk(&src.join("etc")) {
            let target = p
                .join("etc")
                .join(entry.strip_prefix(src.join("etc")).unwrap());
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::copy(&entry, target).unwrap();
        }
    }

    fn git_installed() -> bool {
        program_files()
            .join("Git")
            .join("bin")
            .join("bash.exe")
            .is_file()
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cli_ts_1305_the_variable_selects_a_portable_git_bash() {
        if !git_installed() {
            eprintln!("skip: Git for Windows is not installed");
            return;
        }
        let p =
            std::env::temp_dir().join(format!("oxigent-cli-portable-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        portable_git(&p);
        let bash = p.join("bin").join("bash.exe");
        let r = run(
            vec![bash_call("cygpath -w /"), done()],
            no_setup,
            move |cli, url| {
                cli.base_url(url).env("OXIGENT_GIT_BASH_PATH", &bash).args([
                    "Where is root?",
                    "--allowed-tools",
                    "Bash",
                ])
            },
        )
        .await;
        let results = tool_results(&r.requests);
        let text = result_text(&results[0]);
        let _ = std::fs::remove_dir_all(&p);
        if text.contains("Top-level not found") {
            eprintln!("notice: this Git launcher cannot start the partial portable copy: {text}");
            return;
        }
        let root = text.trim().trim_end_matches('\\').to_lowercase();
        let expected = p
            .display()
            .to_string()
            .trim_end_matches('\\')
            .to_lowercase();
        assert_eq!(root, expected, "{results:?}");
    }

    fn bash_call(command: &str) -> String {
        bash(command)
    }

    /// C001-TS-1306, its tool-result step; C001-T-087 adds the start-up warning step. Named
    /// `nogitbash_` so it also runs in the job without Git for Windows (critic CR-50).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn nogitbash_cli_ts_1306_a_variable_naming_no_file_gives_the_shell_not_found_result() {
        let r = run(vec![bash("echo hi"), done()], no_setup, |cli, url| {
            cli.base_url(url)
                .env("OXIGENT_GIT_BASH_PATH", r"C:\nope\bash.exe")
                .args(["Say hi", "--allowed-tools", "Bash"])
        })
        .await;
        let results = tool_results(&r.requests);
        assert!(is_error(&results[0]), "{results:?}");
        assert!(
            result_text(&results[0]).contains(r"C:\nope\bash.exe"),
            "{results:?}"
        );
        // C001-T-087: the start-up warning naming the Git Bash path option (ERR-DIAG-012).
        let warning = r.out.stderr.lines().any(|l| {
            l.starts_with("warning: ") && l.contains("OXIGENT_GIT_BASH_PATH") && l.contains("nope")
        });
        assert!(warning, "{:?}", r.out);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cli_ts_1307_an_empty_variable_uses_discovery() {
        if !git_installed() {
            eprintln!("skip: Git for Windows is not installed");
            return;
        }
        let r = run(vec![bash("echo ok"), done()], no_setup, |cli, url| {
            cli.base_url(url).env("OXIGENT_GIT_BASH_PATH", "").args([
                "Say ok",
                "--allowed-tools",
                "Bash",
            ])
        })
        .await;
        let results = tool_results(&r.requests);
        assert_eq!(result_text(&results[0]).trim(), "ok", "{results:?}");
    }
}

// C001-TS-1322 and C001-TS-1323: the WebFetch page request with and without the proxy opt-in.

const DOCS: &str = "192.0.2.10";

struct PageServer {
    addr: SocketAddr,
    requests: Arc<Mutex<Vec<String>>>,
}

async fn page_server(body: &'static str) -> PageServer {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let requests: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = Arc::clone(&requests);
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let seen = Arc::clone(&seen);
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match socket.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                seen.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&buf).into_owned());
                let answer = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(answer.as_bytes()).await;
                let _ = socket.shutdown().await;
            });
        }
    });
    PageServer { addr, requests }
}

/// The user text of the WebFetch secondary request (no tools, its own prompt).
fn secondary(requests: &[RecordedRequest]) -> String {
    requests
        .iter()
        .find(|r| r.body.get("tools").is_none())
        .map(|r| r.body["messages"].to_string())
        .unwrap_or_default()
}

/// One WebFetch run: the binary with the test connector, the forwarding proxy in `HTTP_PROXY`,
/// `OXIGENT_WEBFETCH_PROXY` as `opt_in` (`None`: unset) and, with `route_docs`, the address of
/// "docs.example.test" routed to the page server (otherwise a direct attempt is refused).
/// Returns the proxy's request count, the page server's request count and the secondary text.
async fn fetch_run(
    opt_in: Option<&'static str>,
    route_docs: bool,
    setup: impl FnOnce(&Path) + Send + 'static,
) -> (usize, usize, String, CliOutput) {
    let page = page_server("page-1").await;
    let proxy = RecordingProxy::forwarding_to(vec![("docs.example.test:80".to_owned(), page.addr)])
        .unwrap();
    let mock = MockApi::start().await.unwrap();
    mock.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_wf",
        "WebFetch",
        &json!({"url": "http://docs.example.test/page", "prompt": "Summarise"}),
    )));
    mock.push(Response::sse(&text_response("msg_2", "summary")));
    mock.push(Response::sse(&text_response("msg_3", "Done.")));
    let docs: IpAddr = DOCS.parse().unwrap();
    let mut routes = serde_json::Map::new();
    for addr in [mock.address(), proxy.address()] {
        routes.insert(addr.to_string(), json!(addr.to_string()));
    }
    if route_docs {
        routes.insert(
            SocketAddr::new(docs, 80).to_string(),
            json!(page.addr.to_string()),
        );
    }
    let table = json!({"hosts": {"docs.example.test": [DOCS]}, "routes": routes}).to_string();
    let (url, proxy_url) = (mock.base_url(), proxy.url());
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        setup(cli.home());
        let mut cli = cli
            .base_url(&url)
            .test_connector(&table)
            .env("HTTP_PROXY", &proxy_url)
            .args(["Fetch it", "--allowed-tools", "WebFetch"])
            .stdin(StdinMode::Closed);
        if let Some(value) = opt_in {
            cli = cli.env("OXIGENT_WEBFETCH_PROXY", value);
        }
        cli.run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    let proxied = proxy.requests().len();
    let direct = page.requests.lock().unwrap().len();
    (proxied, direct, secondary(&mock.requests()), out)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1322_webfetch_page_request_with_oxigent_webfetch_proxy() {
    // Proxy rows: no route for "docs.example.test", so a direct attempt would be refused and
    // the page would not reach the secondary request; the proxy records the one request.
    // Direct rows: the route leads to the page server and the proxy records nothing.
    let rows: [(&str, Option<&'static str>, bool); 4] = [
        ("is \"1\"", Some("1"), true),
        ("is \"no\"", Some("no"), true),
        ("is \"\"", Some(""), false),
        ("is unset", None, false),
    ];
    let mut failed = Vec::new();
    for (state, value, via_proxy) in rows {
        let (proxied, direct, secondary, out) = fetch_run(value, !via_proxy, no_setup).await;
        let expected = if via_proxy { 1 } else { 0 };
        if proxied != expected || direct != 1 || !secondary.contains("page-1") {
            failed.push(format!(
                "{state}: proxy {proxied} (expected {expected}), page server {direct}, page-1 in secondary {}\n{out:?}",
                secondary.contains("page-1")
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1323_a_trusted_project_settings_file_cannot_give_the_opt_in() {
    let (proxied, direct, secondary, out) = fetch_run(None, true, |home| {
        let repo = home.join("repo");
        trust(home, &repo);
        write(
            &repo.join(".claude").join("settings.json"),
            &json!({"env": {"OXIGENT_WEBFETCH_PROXY": "1"}}).to_string(),
        );
    })
    .await;
    assert_eq!(proxied, 0, "{out:?}");
    assert_eq!(
        direct, 1,
        "one direct connection reached the page server: {out:?}"
    );
    assert!(secondary.contains("page-1"), "{out:?}");
}

/// A line-based conversation with a terminal in the `pty` capture mode of C001-T-083 (standard
/// input and standard error on the terminal, standard output captured apart; C001-T-084, D-042):
/// types each line after the previous answer appeared, then ends the input.
async fn line_based(answers: &[&str], lines: &[&str]) -> Run {
    let mock = MockApi::start().await.unwrap();
    for (n, a) in answers.iter().enumerate() {
        mock.push(Response::sse(&text_response(&format!("msg_{n}"), a)));
    }
    let url = mock.base_url();
    let pairs: Vec<(String, String)> = lines
        .iter()
        .zip(answers)
        .map(|(l, a)| ((*l).to_owned(), format!("{a}\n")))
        .collect();
    let out = tokio::task::spawn_blocking(move || {
        let mut process = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        for (line, answer) in pairs {
            process.type_line(&line).unwrap();
            process.wait_for_stdout(&answer, WAIT).unwrap();
        }
        process.close_stdin().unwrap();
        process.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    Run {
        out,
        requests: mock.requests(),
    }
}

/// C001-TS-1205 (C001-T-084 extension of C001-TC-080, D-042).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1205_each_turn_of_a_conversation_writes_its_own_line() {
    let r = line_based(
        &["Answer one", "Answer two"],
        &["Question one", "Question two"],
    )
    .await;
    assert_eq!(r.out.stdout, "Answer one\nAnswer two\n", "{:?}", r.out);
    assert_eq!(r.out.exit.code, Some(0), "{:?}", r.out);
}

/// C001-TS-1208 (C001-T-084 extension of C001-TC-080, D-042).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1208_preset_prompt_in_a_line_based_conversation() {
    let r = line_based(&["Hello."], &["Hi"]).await;
    let system = system_of(&r.requests[0]);
    assert!(system.starts_with(system::preset_text()), "{system}");
}

/// C001-TS-1292 (C001-T-087 extension of C001-TC-080, D-042).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1292_an_error_result_writes_nothing_to_standard_output() {
    let mock = MockApi::start().await.unwrap();
    mock.push(Response::error(
        400,
        "invalid_request_error",
        "max_tokens too large",
    ));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        CliRun::new(oxigent_binary())
            .base_url(&url)
            .args(["Say hello", "--output-format", "text"])
            .stdin(StdinMode::Closed)
            .run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(out.stdout, "", "{out:?}");
    assert!(out.stderr.contains("error: api_error\n  "), "{out:?}");
    assert!(out.stderr.contains("max_tokens too large"), "{out:?}");
    assert_eq!(out.exit.code, Some(1), "{out:?}");
}

/// C001-TS-1211 (C001-T-087 extension of C001-TC-080, D-042).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_ts_1211_an_invalid_user_settings_file_is_skipped_with_a_warning() {
    let r = run(
        vec![text_response("msg_1", "Hello.")],
        |home| write(&user_settings(home), "{ not json"),
        args(&["Say hello"]),
    )
    .await;
    let file = user_settings(r.home()).display().to_string();
    let warning = r
        .out
        .stderr
        .lines()
        .any(|l| l.starts_with("warning: ") && l.contains(&file));
    assert!(warning, "{:?}", r.out);
    assert_eq!(r.out.stdout, "Hello.\n", "{:?}", r.out);
    assert_eq!(r.out.exit.code, Some(0), "{:?}", r.out);
}
