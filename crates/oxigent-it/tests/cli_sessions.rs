//! C001-T-087: the session flags, the exit codes and the standard-error reports of the `oxigent`
//! binary, against the mock Messages API server without a terminal on standard input
//! (C001-REQ-1227 to C001-REQ-1232).
//!
//! The sessions of a scenario's storage are saved by earlier runs of the binary in the same home
//! ([`CliRun::in_home_of`]): each earlier run's prompt is the session's message text.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use oxigent_it::cli::{CliOutput, CliRun, StdinMode, mock_api, oxigent_binary};
use oxigent_it::mock_api::{RecordedRequest, Response};
use serde_json::{Value, json};
use support::{text_reply, text_response, tool_call};

const WAIT: Duration = Duration::from_secs(90);

/// The failed-run status `<F>` of the CAP-12 conventions.
const F: i32 = 1;

/// The usage-error status `<U>`.
const U: i32 = 2;

/// The SDK-error status (ERR-CLI-003).
const SDK_ERROR: i32 = 3;

const MODEL: &str = "claude-opus-5-5";

/// One run against a fresh mock answering `responses`: in a new home, or in the home of `earlier`.
/// `configure` gets the builder (mock base URL set, standard input closed) and the home.
async fn run(
    earlier: Option<&CliOutput>,
    responses: Vec<Response>,
    configure: impl FnOnce(CliRun, &Path) -> CliRun + Send + 'static,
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
        let home = cli.home().to_path_buf();
        configure(cli.base_url(&url).stdin(StdinMode::Closed), &home).run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    (out, mock.requests())
}

fn text(t: &str) -> Response {
    Response::sse(&text_response("msg_t", t))
}

fn api_error_400(message: &str) -> Response {
    Response::error(400, "invalid_request_error", message)
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Saves a session holding `prompt` from a run in `dir` (`None`: `<home>/repo`), in a new home
/// or in the home of `earlier`; returns the run's output and the session ID of its `json` result.
async fn save_session(
    earlier: Option<&CliOutput>,
    dir: Option<&'static str>,
    prompt: &'static str,
) -> (CliOutput, String) {
    let (out, _) = run(earlier, vec![text("Noted.")], move |cli, home| {
        let cli = cli.args([prompt, "--output-format", "json"]);
        match dir {
            Some(d) => {
                std::fs::create_dir_all(home.join(d)).unwrap();
                cli.current_dir(home.join(d))
            }
            None => cli,
        }
    })
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let result: Value = serde_json::from_str(out.stdout.trim()).unwrap();
    let id = result["session_id"].as_str().unwrap().to_owned();
    (out, id)
}

/// The text of a request body.
fn body(request: &RecordedRequest) -> String {
    request.body.to_string()
}

/// The transcripts of the app's session storage under `home`.
fn transcripts(home: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let projects = home.join(".oxigent").join("projects");
    for project in std::fs::read_dir(projects).into_iter().flatten().flatten() {
        for file in std::fs::read_dir(project.path().join("sessions"))
            .into_iter()
            .flatten()
            .flatten()
        {
            if file.path().extension().is_some_and(|e| e == "jsonl") {
                found.push(file.path());
            }
        }
    }
    found.sort();
    found
}

/// Whether standard error states that no matching session exists (ERR-SES-001).
fn no_session(out: &CliOutput) -> bool {
    let err = &out.stderr;
    err.starts_with("error: ")
        && (err.contains("not found") || err.contains("no session to continue"))
        && err.contains("(ERR-SES-001)")
}

// C001-TS-1265 to C001-TS-1267: continue and resume.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1265_most_recent_session_of_the_folder_is_continued() {
    let (s1, _) = save_session(None, None, "S1-TEXT").await;
    let (s2, _) = save_session(Some(&s1), None, "S2-TEXT").await;
    let (s3, _) = save_session(Some(&s2), Some("other"), "S3-TEXT").await;
    let (out, requests) = run(Some(&s3), vec![text("Going on.")], |cli, _| {
        cli.args(["Go on", "--continue"])
    })
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let first = body(&requests[0]);
    assert!(
        first.contains("S2-TEXT") && first.contains("Go on"),
        "{first}"
    );
    assert!(
        !first.contains("S1-TEXT") && !first.contains("S3-TEXT"),
        "{first}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1266_the_working_directory_flag_decides_which_folders_session_is_continued()
 {
    let (s3, _) = save_session(None, Some("other"), "S3-TEXT").await;
    // Revised at G2 065fd8e (SW-A-09): "<home>/other" exists before the run (the run that saved
    // S3 ran there); the mock's default "OK" answers.
    assert!(s3.home().join("other").is_dir());
    let (out, requests) = run(Some(&s3), vec![], |cli, home| {
        let other = home.join("other");
        cli.args(["Go on", "--continue", "--cwd"]).arg(other)
    })
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(body(&requests[0]).contains("S3-TEXT"), "{requests:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1267_resume_an_older_session_by_id() {
    let (s1, id) = save_session(None, None, "S1-TEXT").await;
    let (s2, _) = save_session(Some(&s1), None, "S2-TEXT").await;
    let (out, requests) = run(Some(&s2), vec![text("Going on.")], move |cli, _| {
        cli.args(["Go on", "--resume", &id])
    })
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let first = body(&requests[0]);
    assert!(
        first.contains("S1-TEXT") && first.contains("Go on"),
        "{first}"
    );
    assert!(!first.contains("S2-TEXT"), "{first}");
}

// C001-TS-1268 to C001-TS-1270, C001-TS-1325: no session to continue or resume.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1268_a_session_id_with_path_characters_does_not_reach_files_outside_the_storage()
 {
    let (out, requests) = run(None, vec![text("Leaked.")], |cli, home| {
        let line = json!({"type": "user", "message": {"role": "user", "content": "SECRET-TEXT"}});
        write(&home.join("secret.jsonl"), &format!("{line}\n"));
        cli.args(["Go on", "--resume", "../../secret"])
    })
    .await;
    assert!(out.stderr.starts_with("error: "), "{out:?}");
    assert_ne!(out.exit.code, Some(0), "{out:?}");
    assert!(requests.is_empty(), "{requests:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1269_nothing_to_continue_or_resume() {
    let rows: [&[&str]; 2] = [
        &["--continue"],
        &["--resume", "0b9f6a3e-5c1d-4e8a-9b7f-2d4c6e8a0b1c"],
    ];
    for flag in rows {
        let flag: Vec<String> = flag.iter().map(|f| (*f).to_owned()).collect();
        let label = flag.join(" ");
        let (out, requests) = run(None, vec![text("New.")], move |cli, _| {
            cli.arg("Go on").args(flag)
        })
        .await;
        assert!(no_session(&out), "{label}: {out:?}");
        assert_ne!(out.exit.code, Some(0), "{label}: {out:?}");
        assert!(requests.is_empty(), "{label}: {requests:?}");
        assert!(transcripts(out.home()).is_empty(), "{label}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1270_a_claude_code_session_of_the_folder_is_not_continued() {
    let (out, requests) = run(None, vec![text("New.")], |cli, home| {
        // Claude Code's layout: the folder path with each non-alphanumeric character as "-".
        let repo = home.join("repo").display().to_string();
        let encoded: String = repo
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let line = json!({"type": "user", "cwd": repo, "sessionId": "5d9c1f0e-8a7b-4c3d-9e2f-1a0b3c4d5e6f",
            "message": {"role": "user", "content": "CC-TEXT"}});
        write(
            &home
                .join(".claude")
                .join("projects")
                .join(encoded)
                .join("5d9c1f0e-8a7b-4c3d-9e2f-1a0b3c4d5e6f.jsonl"),
            &format!("{line}\n"),
        );
        cli.args(["Go on", "--continue"])
    })
    .await;
    assert!(no_session(&out), "{out:?}");
    assert!(requests.is_empty(), "{requests:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1325_resuming_a_session_whose_recorded_folder_was_removed_fails_before_any_request()
 {
    let (s1, id) = save_session(None, Some("gone"), "S1-TEXT").await;
    std::fs::remove_dir_all(s1.home().join("gone")).unwrap();
    let files = transcripts(s1.home());
    assert_eq!(files.len(), 1);
    let before = std::fs::read(&files[0]).unwrap();
    // Revised at G2 065fd8e (SW-A-03): the message names the folder in the canonical form that
    // the transcript of S1 records, which is `<home>/gone` since `<home>` is canonical.
    let recorded = String::from_utf8_lossy(&before)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find_map(|r| r["cwd"].as_str().map(str::to_owned))
        .unwrap();
    assert_eq!(recorded, s1.home().join("gone").to_str().unwrap());
    let (out, requests) = run(Some(&s1), vec![], move |cli, _| {
        cli.args(["Go on", "--resume", &id])
    })
    .await;
    let line =
        format!("error: resume: {recorded} does not exist or is not a directory (ERR-CFG-004)\n");
    assert!(out.stderr.starts_with(&line), "{out:?}");
    assert_eq!(out.exit.code, Some(SDK_ERROR), "{out:?}");
    assert!(requests.is_empty(), "{requests:?}");
    assert_eq!(std::fs::read(&files[0]).unwrap(), before);
}

// C001-TS-1271 to C001-TS-1273: exit codes.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1271_success_results_exit_with_0() {
    for stop in ["end_turn", "max_tokens"] {
        let reply = text_reply("msg_1", "Partial or full answer", MODEL, stop);
        let (out, _) = run(None, vec![Response::sse(&reply)], |cli, _| {
            cli.arg("Answer")
        })
        .await;
        assert_eq!(out.exit.code, Some(0), "{stop}: {out:?}");
    }
}

/// The three outcomes of C001-TS-1272 and C001-TS-1308 that end with an error result.
fn max_turns_row() -> Vec<Response> {
    vec![
        Response::sse(&tool_call(
            "msg_1",
            "toolu_1",
            "Read",
            &json!({"file_path": "notes.txt"}),
        )),
        text("Never."),
    ]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1272_error_results_exit_with_the_failed_run_status() {
    let rows: [(&str, Vec<Response>); 3] = [
        ("api_error", vec![api_error_400("bad request")]),
        ("error_max_turns", max_turns_row()),
        (
            "error_during_execution",
            vec![Response::sse(&text_reply("msg_1", "Hm.", MODEL, "mystery"))],
        ),
    ];
    for (label, responses) in rows {
        let (out, _) = run(None, responses, |cli, _| {
            cli.args(["Answer", "--max-turns", "1", "--allowed-tools", "Read"])
        })
        .await;
        assert_eq!(out.exit.code, Some(F), "{label}: {out:?}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1273_a_usage_error_and_a_failed_run_have_different_statuses() {
    let (failed, _) = run(None, vec![api_error_400("bad request")], |cli, _| {
        cli.arg("Answer")
    })
    .await;
    assert_eq!(failed.exit.code, Some(F), "{failed:?}");
    let (usage, _) = run(None, vec![], |cli, _| cli.args(["Answer", "--frobnicate"])).await;
    assert_eq!(usage.exit.code, Some(U), "{usage:?}");
}

// `<U>` differs from `<F>`, and neither is 0.
const _: () = assert!(U != F && U != 0 && F != 0);

// C001-TS-1274, C001-TS-1275, C001-TS-1308: warnings and reports on standard error.

/// `<home>/.oxigent/settings.json` holding "{ not json".
fn broken_user_settings(home: &Path) -> PathBuf {
    let file = home.join(".oxigent").join("settings.json");
    write(&file, "{ not json");
    file
}

/// The `warning: ` lines of standard error.
fn warnings(out: &CliOutput) -> Vec<&str> {
    out.stderr
        .lines()
        .filter(|l| l.starts_with("warning: "))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1274_warning_and_error_in_the_text_format() {
    let (out, _) = run(
        None,
        vec![api_error_400("max_tokens too large")],
        |cli, home| {
            broken_user_settings(home);
            cli.args(["Say hello", "--output-format", "text"])
        },
    )
    .await;
    let warning = warnings(&out);
    assert_eq!(warning.len(), 1, "{out:?}");
    assert!(warning[0].contains("settings.json"), "{out:?}");
    assert!(out.stderr.contains("error: api_error\n  "), "{out:?}");
    assert!(out.stderr.contains("max_tokens too large"), "{out:?}");
    assert!(
        !out.stdout.contains("settings.json") && !out.stdout.contains("max_tokens too large"),
        "{out:?}"
    );
    assert!(out.stdout.is_empty(), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1275_a_withheld_key_notice_goes_to_standard_error() {
    let (out, _) = run(None, vec![text("Hello.")], |cli, home| {
        write(
            &home.join("repo").join(".claude").join("settings.json"),
            &json!({"env": {"FOO": "bar"}}).to_string(),
        );
        cli.arg("Say hello")
    })
    .await;
    assert!(warnings(&out).iter().any(|w| w.contains("env")), "{out:?}");
    assert!(!out.stdout.contains("env"), "{out:?}");
    assert!(!out.stderr.contains("bar"), "no value: {out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1308_report_of_an_error_result() {
    let rows: [(&str, Vec<Response>, &[&str]); 2] = [
        (
            "error_during_execution",
            vec![Response::sse(&text_reply(
                "msg_1",
                "Hm.",
                MODEL,
                "future_reason",
            ))],
            &[],
        ),
        (
            "max_turns",
            vec![
                Response::sse(&tool_call(
                    "msg_1",
                    "toolu_1",
                    "Bash",
                    &json!({"command": "true"}),
                )),
                text("Never."),
            ],
            &["--max-turns", "1"],
        ),
    ];
    for (named, responses, extra) in rows {
        let extra: Vec<String> = extra.iter().map(|a| (*a).to_owned()).collect();
        let (out, _) = run(None, responses, move |cli, _| {
            cli.args(["Go", "--output-format", "text"]).args(extra)
        })
        .await;
        let report = format!("error: {named}\n  ");
        assert!(out.stderr.contains(&report), "{named}: {out:?}");
        assert_eq!(out.exit.code, Some(F), "{named}: {out:?}");
    }
}

// C001-TS-1334: a proxy value that is not an http or https URL.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_sessions_ts_1334_a_proxy_variable_ends_the_run_with_the_start_error_status() {
    const ALL: [&str; 4] = ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"];
    let rows: [(&str, &str, [&str; 2]); 2] = [
        (
            "HTTPS_PROXY",
            "socks5://user:s3cret@127.0.0.1:1080",
            ["s3cret", "127.0.0.1:1080"],
        ),
        ("http_proxy", "proxy.local:3128", ["proxy.local", "3128"]),
    ];
    for (variable, value, hidden) in rows {
        // Revised at G2 065fd8e (SW-A-07): the row's variable under exactly its name, the other
        // three names unset (on Windows the harness keeps only the last spelling of a name).
        let (out, requests) = run(None, vec![], move |mut cli, _| {
            for name in ALL.iter().filter(|n| **n != variable) {
                cli = cli.env_remove(*name);
            }
            cli.env(variable, value).arg("Say hello")
        })
        .await;
        let line =
            format!("error: {variable}: the value is not an http or https URL (ERR-CFG-021)\n");
        assert!(out.stderr.contains(&line), "{variable}: {out:?}");
        for h in hidden {
            assert!(!out.stderr.contains(h), "{variable}: {h}: {out:?}");
        }
        assert_eq!(out.exit.code, Some(SDK_ERROR), "{variable}: {out:?}");
        assert_ne!(out.exit.code, Some(F));
        assert!(requests.is_empty(), "{variable}: {requests:?}");
        assert!(out.stdout.is_empty(), "{variable}: {out:?}");
    }
}
