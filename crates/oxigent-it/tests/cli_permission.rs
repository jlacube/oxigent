//! C001-TC-087 (C001-T-085): the permission prompt of the `oxigent` binary at the terminal and
//! the denial without one, against the mock Messages API server. Runs with a terminal use the
//! `pty` capture mode of C001-T-083 (standard input and standard error on the terminal, standard
//! output captured apart); runs without one close or pipe standard input.
//!
//! - The "no connection attempt" step of C001-TS-1236 (Q-connectorrecords-02, critic CR-66):
//!   the binary's test-connector table routes "example.com" to a local recording server that
//!   counts the connections it accepts; the count is read when the prompt appears.
//! - The half-attached rows of C001-TS-1277 start the binary through the platform shell inside
//!   the pseudo terminal, with standard error redirected to a file or standard input from a pipe
//!   (the wrapper of the C001-TS-1332 test).
//! - Paths named in expected rules are canonical (the call names the canonical path), so the
//!   lexical and resolved forms of IF-011 §9 "Both forms" are equal and one rule is shown: the
//!   temporary home lies under a symbolic link on macOS (`/var`) and may hold an 8.3 short name
//!   on Windows.
//! - On Windows the pseudo console re-renders the screen, so a check of a whole prompt line looks
//!   for the line's text without its leading spaces; the exact line, its indent and line end
//!   included, is checked on Linux and macOS.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use oxigent_core::store::key::{canonical_path, project_dir_blocking};
use oxigent_it::cli::{CliOutput, CliProcess, CliRun, StdinMode, mock_api, oxigent_binary};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::{Value, json};
use support::{text_response, tool_call, tool_calls};

const WAIT: Duration = Duration::from_secs(90);

/// How long a test waits to see that no second prompt comes.
const QUIET: Duration = Duration::from_millis(1500);

/// The start of the prompt's last line, with or without allow always.
const ASK: &str = "Allow? [y] once, [n] deny";

/// The last line of a prompt that offers allow always.
const WITH_ALWAYS: &str = "Allow? [y] once, [n] deny, [a] always:";

/// The last line of a prompt without allow always.
const WITHOUT_ALWAYS: &str = "Allow? [y] once, [n] deny:";

/// The heading of the updates that allow always saves.
const SAVED: &str = "Saved for this folder if you answer a:";

const DENIED: &str = "denied by the user";
const NO_TERMINAL: &str = "no terminal is available for approval";

fn call(tool: &str, input: Value) -> Response {
    Response::sse(&tool_call("msg_1", "toolu_1", tool, &input))
}

fn bash(command: &str) -> Response {
    call("Bash", json!({"command": command}))
}

fn read(path: &Path) -> Response {
    call("Read", json!({"file_path": path}))
}

fn text(t: &str) -> Response {
    Response::sse(&text_response("msg_2", t))
}

/// Starts `oxigent` in the `pty` capture mode against a fresh mock answering `responses` in
/// order; `prepare` writes files under the run's home and adds the arguments; `body` runs on
/// the live process. Returns `body`'s value, the output and the requests the mock received.
async fn prompted<T: Send + 'static>(
    responses: Vec<Response>,
    prepare: impl FnOnce(CliRun, &MockApi) -> CliRun + Send + 'static,
    body: impl FnOnce(&mut CliProcess, &MockApi) -> T + Send + 'static,
) -> (T, CliOutput, Vec<RecordedRequest>) {
    let mock = Arc::new(mock_api().await.unwrap());
    for r in responses {
        mock.push(r);
    }
    let url = mock.base_url();
    let shared = Arc::clone(&mock);
    let (value, out) = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .terminal_size(50, 200);
        let mut process = prepare(cli, &shared).spawn().unwrap();
        let value = body(&mut process, &shared);
        (value, process.wait(WAIT).unwrap())
    })
    .await
    .unwrap();
    (value, out, mock.requests())
}

/// Runs `oxigent` with standard input closed (no terminal) against a fresh mock answering
/// `responses`; `prepare` adds the arguments.
async fn unattended(
    responses: Vec<Response>,
    prepare: impl FnOnce(CliRun) -> CliRun + Send + 'static,
) -> (CliOutput, Vec<RecordedRequest>) {
    let mock = mock_api().await.unwrap();
    for r in responses {
        mock.push(r);
    }
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary())
            .base_url(&url)
            .stdin(StdinMode::Closed);
        prepare(cli).run(WAIT).unwrap()
    })
    .await
    .unwrap();
    (out, mock.requests())
}

/// Waits for the next prompt and answers it with `answer`.
fn answer(process: &mut CliProcess, answer: &str) {
    process.wait_for_stderr(ASK, WAIT).unwrap();
    process.type_line(answer).unwrap();
}

/// A prepared run in the same home as `home` (kept alive by the caller), in `<home>/<dir>`.
fn in_home(cli: CliRun, home: &Path, dir: &str) -> CliRun {
    cli.env("HOME", home)
        .env("USERPROFILE", home)
        .current_dir(home.join(dir))
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The user settings file under `<home>/.oxigent`.
fn user_settings(home: &Path) -> PathBuf {
    home.join(".oxigent").join("settings.json")
}

/// The saved-permission file of `dir` (C001-IF-010 §1, §3).
fn saved_permissions(home: &Path, dir: &Path) -> PathBuf {
    let project =
        project_dir_blocking(&home.join(".oxigent"), &canonical_path(dir).unwrap()).unwrap();
    project.join("permissions.json")
}

/// The allow rules of the saved-permission file of `<home>/repo`.
fn saved_allow_rules(home: &Path) -> Vec<String> {
    let file = saved_permissions(home, &home.join("repo"));
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    saved["permissions"]["allow"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap().to_owned())
        .collect()
}

/// Every file named `permissions.json` under `dir`.
fn permission_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(permission_files(&path));
        } else if path.file_name().is_some_and(|n| n == "permissions.json") {
            found.push(path);
        }
    }
    found
}

/// The canonical form of `path` (an existing path, or a missing file in an existing directory)
/// in the rule text of IF-011 §9: `//` and the path with `/` separators, without its first `/`.
fn rule_path(path: &Path) -> String {
    let text = match canonical_path(path) {
        Ok(text) => text,
        Err(_) => {
            let parent = canonical_path(path.parent().unwrap()).unwrap();
            let name = path.file_name().unwrap().to_str().unwrap();
            format!("{parent}/{name}")
        }
    };
    let mut rule = String::from("//");
    for c in text.replace('\\', "/").trim_start_matches('/').chars() {
        // The pattern characters are escaped with `\` (IF-011 §9).
        if matches!(c, '*' | '?' | '[' | ']' | '{' | '}' | '\\') {
            rule.push('\\');
        }
        rule.push(c);
    }
    rule
}

/// The canonical path of `path` as the call names it.
fn canonical(path: &Path) -> PathBuf {
    PathBuf::from(canonical_path(path).unwrap())
}

/// The tool result blocks of a request.
fn tool_results(request: &RecordedRequest) -> Vec<Value> {
    request.body["messages"]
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

/// The single tool result of the last request.
fn only_result(requests: &[RecordedRequest]) -> Value {
    let results = tool_results(requests.last().expect("a request"));
    assert_eq!(results.len(), 1, "{results:?}");
    results[0].clone()
}

/// The `json` result on standard output, validated against C001-IF-005.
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

/// The tool names of the permission denials of a `json` result.
fn denials(record: &Value) -> Vec<String> {
    record["permission_denials"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["tool_name"].as_str().unwrap().to_owned())
        .collect()
}

/// Asserts that `lines` appear in the terminal in this order, each after the previous one. On
/// Linux and macOS each is a whole line (CR LF before and after, from the pty's output
/// processing); on Windows the text without leading spaces.
fn assert_lines_in_order(terminal: &str, lines: &[&str]) {
    if let Err(e) = lines_in_order(terminal, lines) {
        panic!("{e}");
    }
}

/// [`assert_lines_in_order`] as a result.
fn lines_in_order(terminal: &str, lines: &[&str]) -> Result<(), String> {
    let mut from = 0;
    for (i, line) in lines.iter().enumerate() {
        // The last line is the prompt's question, followed by the echo of the answer.
        let whole = i + 1 < lines.len();
        let needle = if cfg!(windows) {
            line.trim_start().to_owned()
        } else if whole {
            format!("\r\n{line}\r\n")
        } else {
            format!("\r\n{line}")
        };
        match terminal[from..].find(&needle) {
            // The next line starts at this one's line end.
            Some(at) => from += at + needle.trim_end().len(),
            None => {
                return Err(format!(
                    "{line:?} not found after byte {from}: {terminal:?}"
                ));
            }
        }
    }
    Ok(())
}

// C001-TS-1234, C001-TS-1235: the choices offered.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1234_prompt_with_a_suggested_update_offers_3_choices() {
    let ((), out, requests) = prompted(
        vec![bash("rm -rf build"), text("Understood.")],
        |cli, _| cli.args(["Clean the build", "--permission-mode", "default"]),
        |p, _| answer(p, "n"),
    )
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let t = &out.terminal;
    assert!(t.contains("Tool: Bash"), "{t:?}");
    assert!(t.contains("rm -rf build"), "{t:?}");
    assert!(t.contains(WITH_ALWAYS), "{t:?}");
    assert_lines_in_order(
        t,
        &[SAVED, "  add allow rule Bash(rm -rf build)", WITH_ALWAYS],
    );
    assert_eq!(requests.len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1235_prompt_without_a_suggestion_withholds_allow_always() {
    // An ask rule sends the call to the prompt with no suggestion (C001-REQ-0772).
    let ((), out, _) = prompted(
        vec![bash("rm -rf build")],
        |cli, _| {
            write(
                &user_settings(cli.home()),
                &json!({"permissions": {"ask": ["Bash(rm -rf build)"]}}).to_string(),
            );
            cli.args(["Clean the build", "--permission-mode", "default"])
        },
        |p, _| answer(p, "n"),
    )
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let t = &out.terminal;
    assert!(t.contains("Tool: Bash"), "{t:?}");
    assert!(t.contains(WITHOUT_ALWAYS), "{t:?}");
    assert!(!t.contains("[a] always"), "{t:?}");
    assert!(!t.contains(SAVED), "{t:?}");
}

// C001-TS-1236: a web call in acceptEdits mode, no connection before the answer.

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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1236_a_web_call_in_accept_edits_mode_reaches_the_prompt() {
    let (counter, count) = connection_counter().await;
    let example: IpAddr = "192.0.2.20".parse().unwrap();
    let seen = Arc::clone(&count);
    let (at_prompt, out, _) = prompted(
        vec![
            call(
                "WebFetch",
                json!({"url": "https://example.com", "prompt": "Summarise"}),
            ),
            text("Understood."),
        ],
        move |cli, mock| {
            let mut routes = serde_json::Map::new();
            routes.insert(
                mock.address().to_string(),
                json!(mock.address().to_string()),
            );
            for port in [80, 443] {
                routes.insert(
                    SocketAddr::new(example, port).to_string(),
                    json!(counter.to_string()),
                );
            }
            let table = json!({"hosts": {"example.com": [example.to_string()]}, "routes": routes});
            cli.test_connector(&table.to_string()).args([
                "Fetch example.com",
                "--permission-mode",
                "acceptEdits",
            ])
        },
        move |p, _| {
            p.wait_for_stderr(ASK, WAIT).unwrap();
            let at_prompt = seen.load(Ordering::SeqCst);
            p.type_line("n").unwrap();
            at_prompt
        },
    )
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let t = &out.terminal;
    assert!(t.contains("Tool: WebFetch"), "{t:?}");
    assert!(t.contains("https://example.com"), "{t:?}");
    assert_eq!(at_prompt, 0, "connections accepted before the answer");
}

// C001-TS-1237 to C001-TS-1240, C001-TS-1316: the answers.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1237_allow_once_runs_the_call_and_asks_again_next_time() {
    let (second_prompt, out, _) = prompted(
        vec![bash("touch one.txt"), bash("touch one.txt"), text("Done.")],
        |cli, _| cli.args(["Touch twice", "--permission-mode", "default"]),
        |p, _| {
            answer(p, "y");
            let second = p.wait_for_stderr(ASK, WAIT).is_ok();
            p.type_line("n").unwrap();
            second
        },
    )
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(second_prompt, "the second call shows a new prompt");
    assert!(out.home().join("repo").join("one.txt").is_file());
    assert_eq!(
        permission_files(&out.home().join(".oxigent")),
        Vec::<PathBuf>::new()
    );
}

/// The tool result of the last request did not deny the call.
fn ran(requests: &[RecordedRequest]) -> bool {
    let text = result_text(&only_result(requests));
    !text.contains(DENIED) && !text.contains(NO_TERMINAL)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1238_allow_always_saves_the_rule_and_later_runs_do_not_ask() {
    // Revised at G2 065fd8e (SW-A-08): each run scripts its Bash call; the first run ends with
    // the mock's default "OK", the later one with "Done.".
    let ((), first, requests) = prompted(
        vec![bash("npm test")],
        |cli, _| cli.args(["Run the tests"]),
        |p, _| answer(p, "a"),
    )
    .await;
    assert_eq!(first.exit.code, Some(0), "{first:?}");
    assert!(first.terminal.contains(WITH_ALWAYS), "{:?}", first.terminal);
    assert!(ran(&requests), "{:?}", only_result(&requests));
    let home = first.home().to_path_buf();
    assert_eq!(saved_allow_rules(&home), ["Bash(npm test)"]);
    assert!(!home.join("repo/.claude/settings.local.json").exists());

    let later_home = home.clone();
    let ((), later, requests) = prompted(
        vec![bash("npm test"), text("Done.")],
        move |cli, _| in_home(cli, &later_home, "repo").args(["Run the tests"]),
        |_, _| {},
    )
    .await;
    assert_eq!(later.exit.code, Some(0), "{later:?}");
    assert!(!later.terminal.contains(ASK), "{:?}", later.terminal);
    assert!(ran(&requests), "{:?}", only_result(&requests));
    drop(first);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1239_a_saved_rule_does_not_apply_in_another_project() {
    let ((), out, _) = prompted(
        vec![bash("npm test")],
        |cli, _| {
            let home = cli.home().to_path_buf();
            write(
                &saved_permissions(&home, &home.join("repo")),
                &json!({"permissions": {"allow": ["Bash(npm test)"]}}).to_string(),
            );
            std::fs::create_dir(home.join("other")).unwrap();
            cli.current_dir(home.join("other")).args(["Run the tests"])
        },
        |p, _| answer(p, "n"),
    )
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(out.terminal.contains("Tool: Bash"), "{:?}", out.terminal);
    assert!(out.terminal.contains("npm test"), "{:?}", out.terminal);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1316_allow_always_for_a_read_outside_the_folder_saves_the_file_rule() {
    let ((), first, requests) = prompted(
        vec![],
        |cli, mock| {
            let home = cli.home().to_path_buf();
            write(&home.join("notes.txt"), "N-1");
            write(&home.join("other.txt"), "O-1");
            mock.push(read(&canonical(&home.join("notes.txt"))));
            mock.push(text("Done."));
            cli.args(["Read my notes"])
        },
        |p, _| answer(p, "a"),
    )
    .await;
    assert_eq!(first.exit.code, Some(0), "{first:?}");
    let home = first.home().to_path_buf();
    let rule = format!("Read({})", rule_path(&home.join("notes.txt")));
    let t = &first.terminal;
    let line = format!("  add allow rule {rule}");
    assert_lines_in_order(t, &[SAVED, &line, WITH_ALWAYS]);
    let start = t.find(SAVED).unwrap();
    let end = t[start..].find(WITH_ALWAYS).unwrap() + start;
    assert_eq!(
        t[start..end].matches("add ").count(),
        1,
        "exactly one update line: {:?}",
        &t[start..end]
    );
    assert!(!t.contains("add working directory"), "{t:?}");
    assert!(result_text(&only_result(&requests)).contains("N-1"));
    let file = saved_permissions(&home, &home.join("repo"));
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(saved_allow_rules(&home), std::slice::from_ref(&rule));
    assert!(
        !saved.to_string().contains("additionalDirectories"),
        "{saved}"
    );

    let later_home = home.clone();
    let ((), later, _) = prompted(
        vec![],
        move |cli, mock| {
            mock.push(read(&canonical(&later_home.join("other.txt"))));
            in_home(cli, &later_home, "repo").args(["Read the other file"])
        },
        |p, _| answer(p, "n"),
    )
    .await;
    assert_eq!(later.exit.code, Some(0), "{later:?}");
    assert!(
        later.terminal.contains("Tool: Read"),
        "{:?}",
        later.terminal
    );
    drop(first);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1240_deny_keeps_the_file_system_unchanged_and_informs_the_model() {
    let ((), out, requests) = prompted(
        vec![bash("rm -rf build"), text("Understood.")],
        |cli, _| {
            std::fs::create_dir(cli.home().join("repo").join("build")).unwrap();
            cli.args(["Clean the build", "--output-format", "json"])
        },
        |p, _| answer(p, "n"),
    )
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(out.home().join("repo").join("build").is_dir());
    assert_eq!(requests.len(), 2);
    let result = only_result(&requests);
    assert_eq!(result["is_error"], true, "{result}");
    assert!(result_text(&result).contains(DENIED), "{result}");
    assert_eq!(denials(&json_result(&out)), ["Bash"]);
}

// C001-TS-1276 to C001-TS-1279: no terminal.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1276_unattended_run_denies_a_call_that_needs_approval() {
    let (out, requests) = unattended(vec![bash("touch x"), text("Could not.")], |cli| {
        cli.args([
            "Create x",
            "--permission-mode",
            "default",
            "--output-format",
            "json",
        ])
    })
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(!out.home().join("repo").join("x").exists());
    assert_eq!(requests.len(), 2);
    let result = only_result(&requests);
    assert_eq!(result["is_error"], true, "{result}");
    assert!(result_text(&result).contains(NO_TERMINAL), "{result}");
    assert_eq!(denials(&json_result(&out)), ["Bash"]);
}

/// Runs `oxigent "Create x"` through the platform shell inside a pseudo terminal, with standard
/// error redirected to a file (`stderr_to_file`) or standard input from an empty pipe. Returns
/// the output, the redirect file's text and the requests.
async fn half_attached(stderr_to_file: bool) -> (CliOutput, String, Vec<RecordedRequest>) {
    let mock = mock_api().await.unwrap();
    mock.push(bash("touch x"));
    mock.push(text("Could not."));
    let url = mock.base_url();
    let (out, captured) = tokio::task::spawn_blocking(move || {
        let binary = oxigent_binary();
        let shell = if cfg!(windows) { "cmd.exe" } else { "/bin/sh" };
        let run = CliRun::new(shell);
        let file = run.home().join("stderr.txt");
        let args = shell_line(&binary, &file, stderr_to_file);
        let out = run
            .base_url(&url)
            .args(args)
            .stdin(StdinMode::Pty)
            .terminal_size(50, 200)
            .run(WAIT)
            .unwrap();
        let captured = std::fs::read_to_string(&file).unwrap_or_default();
        (out, captured)
    })
    .await
    .unwrap();
    (out, captured, mock.requests())
}

/// The shell arguments that start the binary with standard error redirected to `file`, or
/// with standard input from an empty pipe.
fn shell_line(binary: &Path, file: &Path, stderr_to_file: bool) -> Vec<String> {
    if cfg!(windows) {
        // A script file avoids a second layer of command-line quoting through cmd.exe.
        let script = file.with_file_name("run.cmd");
        let line = if stderr_to_file {
            format!(
                "@\"{}\" \"Create x\" --permission-mode default 2>\"{}\"\r\n",
                binary.display(),
                file.display()
            )
        } else {
            format!(
                "@type nul | \"{}\" \"Create x\" --permission-mode default\r\n",
                binary.display()
            )
        };
        std::fs::write(&script, line).unwrap();
        vec!["/D".into(), "/C".into(), script.display().to_string()]
    } else {
        let line = if stderr_to_file {
            format!(
                "exec '{}' 'Create x' --permission-mode default 2>'{}'",
                binary.display(),
                file.display()
            )
        } else {
            format!(
                "true | exec '{}' 'Create x' --permission-mode default",
                binary.display()
            )
        };
        vec!["-c".into(), line]
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1277_a_half_attached_terminal_counts_as_no_terminal() {
    for (row, stderr_to_file) in [
        ("stdin pty, stderr file", true),
        ("stdin pipe, stderr pty", false),
    ] {
        let (out, captured, requests) = half_attached(stderr_to_file).await;
        assert_eq!(out.exit.code, Some(0), "{row}: {out:?} {captured:?}");
        assert!(!out.home().join("repo").join("x").exists(), "{row}");
        assert_eq!(requests.len(), 2, "{row}: {out:?} {captured:?}");
        let result = only_result(&requests);
        assert!(
            result_text(&result).contains(NO_TERMINAL),
            "{row}: {result}"
        );
        assert!(!out.stdout.contains(ASK), "{row}: {:?}", out.stdout);
        assert!(!captured.contains(ASK), "{row}: {captured:?}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1278_piped_y_does_not_approve_a_call() {
    let mock = mock_api().await.unwrap();
    mock.push(bash("touch x"));
    mock.push(text("Could not."));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let mut process = CliRun::new(oxigent_binary())
            .base_url(&url)
            .args(["Create x", "--permission-mode", "default"])
            .stdin(StdinMode::Pipe)
            .spawn()
            .unwrap();
        process.write(b"y\ny\n").unwrap();
        process.close_stdin().unwrap();
        process.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    let requests = mock.requests();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(!out.home().join("repo").join("x").exists());
    let result = only_result(&requests);
    assert!(result_text(&result).contains(NO_TERMINAL), "{result}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1279_concurrent_web_calls_are_each_denied() {
    let both = tool_calls(
        "msg_1",
        &[
            (
                "toolu_a",
                "WebFetch",
                json!({"url": "https://a.example", "prompt": "Summarise"}),
            ),
            (
                "toolu_b",
                "WebFetch",
                json!({"url": "https://b.example", "prompt": "Summarise"}),
            ),
        ],
        "tool_use",
    );
    let (out, requests) = unattended(vec![Response::sse(&both), text("Could not.")], |cli| {
        cli.args(["Fetch both", "--output-format", "json"])
    })
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let results = tool_results(requests.last().unwrap());
    assert_eq!(results.len(), 2, "{results:?}");
    for result in &results {
        assert!(result_text(result).contains(NO_TERMINAL), "{result}");
    }
    assert_eq!(denials(&json_result(&out)), ["WebFetch", "WebFetch"]);
}

// C001-TS-1296: concurrent requests, one prompt at a time, in either order (Q-d049order-01).

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1296_concurrent_approval_requests_are_shown_one_at_a_time() {
    let ((early, second), out, requests) = prompted(
        vec![],
        |cli, mock| {
            let outside = cli.home().join("outside");
            write(&outside.join("a.txt"), "alpha");
            write(&outside.join("b.txt"), "beta");
            let both = tool_calls(
                "msg_1",
                &[
                    (
                        "toolu_a",
                        "Read",
                        json!({"file_path": canonical(&outside.join("a.txt"))}),
                    ),
                    (
                        "toolu_b",
                        "Read",
                        json!({"file_path": canonical(&outside.join("b.txt"))}),
                    ),
                ],
                "tool_use",
            );
            mock.push(Response::sse(&both));
            mock.push(text("Done."));
            cli.args(["Read both files", "--permission-mode", "default"])
        },
        |p, _| {
            p.wait_for_stderr(ASK, WAIT).unwrap();
            // No second prompt while the first is unanswered.
            let early = p.wait_for_stderr(ASK, QUIET).is_ok();
            p.type_line("n").unwrap();
            let second = p.wait_for_stderr(ASK, WAIT).is_ok();
            p.type_line("y").unwrap();
            (early, second)
        },
    )
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(!early, "a second prompt before the first answer");
    assert!(second, "no prompt after the first answer");
    // The first prompt's file is the one named before the first question; the other file is
    // named only after it.
    let t = &out.terminal;
    let first_prompt = t.find(ASK).unwrap();
    let a = t.find("a.txt").unwrap();
    let b = t.find("b.txt").unwrap();
    let (denied, allowed, allowed_at) = if a < first_prompt {
        (("toolu_a", "alpha"), ("toolu_b", "beta"), b)
    } else {
        (("toolu_b", "beta"), ("toolu_a", "alpha"), a)
    };
    assert!(
        a.min(b) < first_prompt && first_prompt < allowed_at,
        "{t:?}"
    );
    let results = tool_results(requests.last().unwrap());
    let by_id = |id: &str| results.iter().find(|r| r["tool_use_id"] == id).unwrap();
    assert_eq!(by_id(denied.0)["is_error"], true, "{results:?}");
    assert!(
        result_text(by_id(allowed.0)).contains(allowed.1),
        "{results:?}"
    );
    for result in &results {
        assert!(!result_text(result).contains(denied.1), "{results:?}");
    }
}

// C001-TS-1317, C001-TS-1318: the update lines.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1317_the_prompt_lists_the_update_of_each_call() {
    type Row = (&'static str, fn(&Path) -> (Response, String));
    let rows: [Row; 4] = [
        ("Bash npm test", |_| {
            (bash("npm test"), "add allow rule Bash(npm test)".to_owned())
        }),
        ("WebFetch", |_| {
            (
                call(
                    "WebFetch",
                    json!({"url": "https://docs.example.test/a", "prompt": "Summarise"}),
                ),
                "add allow rule WebFetch(domain:docs.example.test)".to_owned(),
            )
        }),
        ("Write out.txt", |home| {
            let path = canonical(home).join("out.txt");
            (
                call("Write", json!({"file_path": path, "content": "x"})),
                format!("add allow rule Edit({})", rule_path(&home.join("out.txt"))),
            )
        }),
        ("Grep src", |home| {
            let path = canonical(&home.join("src"));
            (
                call("Grep", json!({"pattern": "TODO", "path": path})),
                format!(
                    "add allow rule Read({}) (this directory and everything in it)",
                    rule_path(&home.join("src"))
                ),
            )
        }),
    ];
    let mut failed = Vec::new();
    for (name, row) in rows {
        let ((), out, _) = prompted(
            vec![],
            move |cli, mock| {
                let home = cli.home().to_path_buf();
                std::fs::create_dir(home.join("src")).unwrap();
                let (response, _) = row(&home);
                // The mock's default "OK" ends the run (CAP-12 test setup, C001-T-137).
                mock.push(response);
                cli.args(["Go", "--permission-mode", "default"])
            },
            |p, _| answer(p, "n"),
        )
        .await;
        let (_, line) = row(out.home());
        let indented = format!("  {line}");
        let t = &out.terminal;
        let found = lines_in_order(t, &[SAVED, &indented, WITH_ALWAYS]);
        // Revised at G2 065fd8e (SW-A-02): the listed rule is exactly that one line.
        let one_line = t.find(SAVED).is_some_and(|start| {
            t[start..]
                .find(WITH_ALWAYS)
                .is_some_and(|end| t[start..start + end].matches("add ").count() == 1)
        });
        if found.is_err() || !one_line || out.exit.code != Some(0) {
            failed.push(format!("{name}: {line:?}: {out:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// `@unix` (D-045): on Windows the update line is checked by the `win_escape_` tests of the cli
/// crate (C001-T-106).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_permission_ts_1318_the_rule_text_of_a_shown_update_is_escaped_the_saved_rule_is_not() {
    let ((), out, _) = prompted(
        vec![],
        |cli, mock| {
            let home = cli.home().to_path_buf();
            let file = home.join("a\u{1b}[2Kb.txt");
            write(&file, "E-1");
            mock.push(read(&canonical(&file)));
            mock.push(text("Done."));
            cli.args(["Read it"])
        },
        |p, _| answer(p, "a"),
    )
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let t = &out.terminal;
    let start = t.find(SAVED).unwrap();
    let end = t[start..].find(WITH_ALWAYS).unwrap() + start;
    let prompt = &t[..end];
    // U+001B escaped for the terminal; `[` escaped as a pattern character (IF-011 §9).
    assert!(t[start..end].contains("a\\u{1b}\\[2Kb.txt"), "{t:?}");
    assert!(
        !prompt.contains('\u{1b}'),
        "raw U+001B in the prompt: {prompt:?}"
    );
    let home = out.home().to_path_buf();
    let raw = format!("Read({})", rule_path(&home.join("a\u{1b}[2Kb.txt")));
    assert_eq!(saved_allow_rules(&home), [raw]);
}
