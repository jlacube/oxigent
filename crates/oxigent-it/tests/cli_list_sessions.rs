//! C001-TC-121 (C001-T-142): the `--list-sessions` flag of the `oxigent` binary, the CAP-12
//! scenarios of C001-REQ-1258 to C001-REQ-1267 and the listing parts of C001-REQ-1208,
//! C001-REQ-1209, C001-REQ-1235 and C001-REQ-1236, and the two C001-NFR-011 listing runs.
//! C001-TS-1371 is the unit test `listing_ts_1371` of `crates/oxigent-cli/src/sessions.rs`.
//!
//! The sessions are written with the `session_files` helper of C001-T-140 under
//! `<home>/.oxigent`, for `<home>/repo` unless a scenario names another folder. The scenarios with
//! a terminal that read standard output (C001-TS-1337, C001-TS-1363, C001-TS-1365) use the `pty`
//! capture mode (critic CR-92). Records are validated against C001-IF-016.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[cfg(target_os = "linux")]
#[path = "support/lock_watch.rs"]
mod lock_watch;
mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use oxigent_it::cli::{CliOutput, CliProcess, CliRun, StdinMode, mock_api, oxigent_binary};
use oxigent_it::mock_api::{RecordedRequest, Response};
use oxigent_it::schema::Schemas;
use oxigent_it::session_files::{
    Transcript, exchanges, image, line, message, prompt, response, session_start, sessions_dir,
    snapshot, utc, write_file, write_transcript,
};
use oxigent_protocol::SessionId;
use serde_json::{Value, json};
use support::text_response;

const WAIT: Duration = Duration::from_secs(90);
const U: i32 = 2;
const SCHEMA: &str = "cli-session-list.schema.json";
const CAPTURE: &str = env!("CARGO_BIN_EXE_cli-capture");

fn storage(home: &Path) -> PathBuf {
    home.join(".oxigent")
}

fn repo(home: &Path) -> PathBuf {
    home.join("repo")
}

/// Session `id` with 1 exchange P1/R1 for `<home>/repo`.
fn one(home: &Path, id: SessionId) -> PathBuf {
    write_transcript(&storage(home), &repo(home), id, &exchanges(id, 1))
}

/// Session `id` for `<home>/repo` whose records after `session_start` are `body`, modified at `at`.
fn session_at(home: &Path, id: SessionId, body: Vec<Value>, at: SystemTime) -> PathBuf {
    Transcript::new(id, body)
        .modified(at)
        .write(&storage(home), &repo(home))
}

/// Session `id` whose transcript holds the complete line "not json" after `session_start`.
fn not_json(home: &Path, id: SessionId) -> PathBuf {
    let canonical = oxigent_it::session_files::canonical(&repo(home));
    let mut bytes = line(&session_start(id, &canonical));
    bytes.extend(b"not json\n");
    write_file(&storage(home), &repo(home), &format!("{id}.jsonl"), &bytes)
}

/// A run of the binary against a fresh mock (default answer "OK"), standard input closed;
/// `configure` adds the flags and writes the storage of the scenario.
async fn run(
    configure: impl FnOnce(CliRun, &Path) -> CliRun + Send + 'static,
) -> (CliOutput, Vec<RecordedRequest>) {
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let home = cli.home().to_path_buf();
        configure(cli.base_url(&url).stdin(StdinMode::Closed), &home).run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    (out, mock.requests())
}

/// `--list-sessions` with `args`, after `setup` wrote the storage.
async fn list(
    args: &'static [&'static str],
    setup: impl FnOnce(&Path) + Send + 'static,
) -> (CliOutput, Vec<RecordedRequest>) {
    run(move |cli, home| {
        setup(home);
        cli.arg("--list-sessions").args(args)
    })
    .await
}

/// Every line of standard output as one C001-IF-016 record, validated.
fn records(out: &CliOutput) -> Vec<Value> {
    let schemas = Schemas::published().unwrap();
    assert!(
        out.stdout.ends_with('\n') || out.stdout.is_empty(),
        "{out:?}"
    );
    out.stdout
        .lines()
        .map(|l| {
            let value: Value = serde_json::from_str(l)
                .unwrap_or_else(|e| panic!("not one JSON object ({e}): {l}\n{out:?}"));
            schemas
                .validate(SCHEMA, &value)
                .unwrap_or_else(|v| panic!("{SCHEMA}: {v:?}\n{l}"));
            value
        })
        .collect()
}

fn ok_and_no_request(out: &CliOutput, requests: &[RecordedRequest]) {
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(
        requests.is_empty(),
        "the mock received {} request(s)",
        requests.len()
    );
}

fn one_line_for(out: &CliOutput, id: SessionId) {
    let lines: Vec<&str> = out.stdout.lines().collect();
    assert_eq!(lines.len(), 1, "{out:?}");
    assert!(lines[0].starts_with(&id.to_string()), "{out:?}");
}

/// The ERR-DIAG-016 warning naming `path`, as one standard-error line.
fn warns_unreadable(stderr: &str, path: &Path) {
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(lines.len(), 1, "{stderr}");
    let rest = lines[0]
        .strip_prefix("warning: transcript ")
        .unwrap_or_else(|| panic!("{stderr}"));
    let (named, reason) = rest
        .split_once(" is unreadable, left out of the list: ")
        .unwrap_or_else(|| panic!("{stderr}"));
    let file = path.file_name().unwrap().to_str().unwrap();
    assert!(named.ends_with(file), "{named} does not name {file}");
    assert!(!reason.is_empty());
}

// C001-REQ-1208, C001-REQ-1209: formats and the terminal.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1336_json_formats_write_only_session_records() {
    for format in ["json", "jsonl"] {
        let (s1, s2, s3) = (
            SessionId::new_random(),
            SessionId::new_random(),
            SessionId::new_random(),
        );
        let s3_path = Arc::new(std::sync::Mutex::new(PathBuf::new()));
        let p = Arc::clone(&s3_path);
        let (out, requests) = run(move |cli, home| {
            one(home, s1);
            one(home, s2);
            *p.lock().unwrap() = not_json(home, s3);
            cli.args(["--list-sessions", "--output-format", format])
        })
        .await;
        ok_and_no_request(&out, &requests);
        let mut ids: Vec<String> = records(&out)
            .iter()
            .map(|r| r["session_id"].as_str().unwrap().to_owned())
            .collect();
        ids.sort();
        let mut expected = vec![s1.to_string(), s2.to_string()];
        expected.sort();
        assert_eq!(ids, expected, "{format}");
        warns_unreadable(&out.stderr, &s3_path.lock().unwrap());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1337_at_a_terminal_no_conversation_starts() {
    let s1 = SessionId::new_random();
    let (out, requests) = run(move |cli, home| {
        one(home, s1);
        cli.pty_capture(CAPTURE).arg("--list-sessions")
    })
    .await;
    ok_and_no_request(&out, &requests);
    one_line_for(&out, s1);
}

// C001-REQ-1235, C001-REQ-1236: usage checks and standard input.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1340_other_flag_values_are_still_usage_errors() {
    let rows: [(&str, &[&str]); 4] = [
        ("--max-turns", &["--max-turns", "0"]),
        ("--output-format", &["--output-format", "xml"]),
        ("--disallowed-tools", &["--disallowed-tools", "Web*"]),
        // D-058 (10-spec Round 55): the ERR-CLI-002 text names the opt-in flag.
        (
            "--allow-bypass-permissions",
            &["--permission-mode", "bypassPermissions"],
        ),
    ];
    for (flag, args) in rows {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let (out, requests) = run(move |cli, home| {
            one(home, SessionId::new_random());
            cli.arg("--list-sessions").args(args)
        })
        .await;
        assert_eq!(out.exit.code, Some(U), "{flag}: {out:?}");
        assert!(out.stderr.contains(flag), "{flag}: {}", out.stderr);
        assert!(out.stdout.is_empty(), "{flag}: {out:?}");
        assert!(requests.is_empty(), "{flag}");
    }
}

/// A listing whose standard input is a pipe holding `input`, closed after it.
async fn list_with_piped(input: &'static [u8], s1: SessionId) -> (CliOutput, Vec<RecordedRequest>) {
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        one(cli.home(), s1);
        let mut process = cli
            .base_url(&url)
            .stdin(StdinMode::Pipe)
            .arg("--list-sessions")
            .spawn()
            .unwrap();
        // A listing never reads standard input; a write error on the closed pipe is expected.
        let _ = process.write(input);
        let _ = process.close_stdin();
        process.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    (out, mock.requests())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1341_empty_or_blank_input_is_no_usage_error() {
    for input in [&b""[..], &b" \n\t\n"[..]] {
        let s1 = SessionId::new_random();
        let (out, requests) = list_with_piped(input, s1).await;
        ok_and_no_request(&out, &requests);
        one_line_for(&out, s1);
    }
    let s1 = SessionId::new_random();
    let (out, requests) = list(&[], move |home| {
        one(home, s1);
    })
    .await; // standard input is the null device (StdinMode::Closed)
    ok_and_no_request(&out, &requests);
    one_line_for(&out, s1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1342_piped_standard_input_is_not_read() {
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    let s1 = SessionId::new_random();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        one(cli.home(), s1);
        let mut process = cli
            .base_url(&url)
            .stdin(StdinMode::Pipe)
            .arg("--list-sessions")
            .spawn()
            .unwrap();
        // An endless stream of "a": write until the pipe closes, as the harness stops writing
        // then; 64 MiB bounds the loop if the app kept the pipe open without reading it.
        let chunk = vec![b'a'; 64 * 1024];
        for _ in 0..1024 {
            if process.write(&chunk).is_err() {
                break;
            }
        }
        process.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    ok_and_no_request(&out, &mock.requests());
    one_line_for(&out, s1);
    assert!(
        !out.stderr.contains("10 485 760") && !out.stderr.contains("10485760"),
        "{}",
        out.stderr
    );
}

// C001-REQ-1258: order and folders.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1356_sessions_of_the_folder_newest_first() {
    let (s1, s2, s3, s4) = (
        SessionId::new_random(),
        SessionId::new_random(),
        SessionId::new_random(),
        SessionId::new_random(),
    );
    let (out, requests) = list(&[], move |home| {
        session_at(
            home,
            s1,
            vec![],
            utc(2026, 12, 1, 7, 15, 45) + Duration::from_millis(900),
        );
        session_at(
            home,
            s2,
            vec![prompt(s2, "hello"), response(s2, "R")],
            utc(2026, 12, 2, 8, 0, 0),
        );
        let mut body = vec![prompt(s3, "fix the build"), response(s3, "R1")];
        body.extend(exchanges(s3, 2).into_iter().skip(2));
        session_at(home, s3, body, utc(2026, 12, 3, 9, 30, 0));
        std::fs::create_dir_all(home.join("other")).unwrap();
        Transcript::new(s4, exchanges(s4, 1))
            .modified(utc(2026, 12, 4, 9, 30, 0))
            .write(&storage(home), &home.join("other"));
    })
    .await;
    ok_and_no_request(&out, &requests);
    assert_eq!(
        out.stdout,
        format!(
            "{s3}  2026-12-03T09:30:00Z  2 turns  fix the build\n\
             {s2}  2026-12-02T08:00:00Z  1 turn  hello\n\
             {s1}  2026-12-01T07:15:45Z  0 turns\n"
        )
    );
    assert!(out.stderr.is_empty(), "{}", out.stderr);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1357_the_working_directory_flag_decides_the_folder() {
    let (s1, s4) = (SessionId::new_random(), SessionId::new_random());
    let (out, _) = run(move |cli, home| {
        let other = home.join("other");
        std::fs::create_dir_all(&other).unwrap();
        one(home, s1);
        write_transcript(&storage(home), &other, s4, &exchanges(s4, 1));
        cli.args(["--list-sessions", "--cwd"]).arg(other)
    })
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    one_line_for(&out, s4);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1358_the_first_entry_is_the_session_a_continue_continues() {
    let sa: SessionId = "11111111-1111-4111-8111-111111111111".parse().unwrap();
    let sb: SessionId = "22222222-2222-4222-8222-222222222222".parse().unwrap();
    let sc = SessionId::new_random();
    let (out, _) = list(&[], move |home| {
        let at = utc(2026, 12, 3, 9, 30, 0);
        session_at(home, sa, vec![prompt(sa, "SA-TEXT"), response(sa, "R")], at);
        session_at(home, sb, vec![prompt(sb, "SB-TEXT"), response(sb, "R")], at);
        session_at(
            home,
            sc,
            vec![prompt(sc, "SC-TEXT"), response(sc, "R")],
            utc(2026, 12, 2, 9, 30, 0),
        );
    })
    .await;
    let firsts: Vec<&str> = out.stdout.lines().map(|l| &l[..36]).collect();
    assert_eq!(firsts, [sb.to_string(), sa.to_string(), sc.to_string()]);
    // A following run with the continue flag in the same home continues SB.
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    let next = tokio::task::spawn_blocking(move || {
        CliRun::in_home_of(oxigent_binary(), &out)
            .base_url(&url)
            .stdin(StdinMode::Closed)
            .args(["Go on", "--continue"])
            .run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(next.exit.code, Some(0), "{next:?}");
    assert!(mock.requests()[0].body.to_string().contains("SB-TEXT"));
}

// C001-REQ-1259, C001-REQ-1260: the text line and the records.

/// A listing in `format` of one session S1 modified at 2026-12-03T09:30:00Z with `body`.
async fn list_one(
    format: &'static str,
    body: impl FnOnce(SessionId) -> Vec<Value> + Send + 'static,
) -> (SessionId, CliOutput) {
    let s1 = SessionId::new_random();
    let (out, requests) = run(move |cli, home| {
        session_at(home, s1, body(s1), utc(2026, 12, 3, 9, 30, 0));
        cli.args(["--list-sessions", "--output-format", format])
    })
    .await;
    ok_and_no_request(&out, &requests);
    (s1, out)
}

/// One exchange whose prompt is `text`.
fn prompted(text: String) -> impl FnOnce(SessionId) -> Vec<Value> + Send + 'static {
    move |s| vec![prompt(s, &text), response(s, "R1")]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1359_the_prompt_start_of_the_text_line() {
    let a50 = "a".repeat(50);
    let e50 = "é".repeat(50);
    /// The records after `session_start` of session S1.
    type Body = Box<dyn FnOnce(SessionId) -> Vec<Value> + Send>;
    let rows: Vec<(&str, Body, String)> = vec![
        (
            "white space runs",
            Box::new(prompted("fix   the\tbuild\nnow".into())),
            "1 turn  fix the build now".into(),
        ),
        (
            "white space at both ends",
            Box::new(prompted("  \thello\r\nworld\n ".into())),
            "1 turn  hello world".into(),
        ),
        (
            "leading white space",
            Box::new(prompted(format!("   {a50}"))),
            format!("1 turn  {a50}"),
        ),
        (
            "50 characters",
            Box::new(prompted(a50.clone())),
            format!("1 turn  {a50}"),
        ),
        (
            "51 characters",
            Box::new(prompted("a".repeat(51))),
            format!("1 turn  {a50}..."),
        ),
        (
            "51 two-byte characters",
            Box::new(|s| {
                let mut body = vec![prompt(s, &"é".repeat(51)), response(s, "R1")];
                body.extend(exchanges(s, 3).into_iter().skip(2));
                body
            }),
            format!("3 turns  {e50}..."),
        ),
        (
            "an image and no text",
            Box::new(|s| {
                vec![
                    message(s, "user", "prompt", json!([image()])),
                    response(s, "R1"),
                ]
            }),
            "1 turn".into(),
        ),
        (
            "white space only",
            Box::new(prompted(" \t\n".into())),
            "1 turn".into(),
        ),
    ];
    for (case, body, rest) in rows {
        let (s1, out) = list_one("text", body).await;
        assert_eq!(
            out.stdout,
            format!("{s1}  2026-12-03T09:30:00Z  {rest}\n"),
            "{case}"
        );
    }
}

/// Whether `text` holds a control or bidirectional formatting character of C001-REQ-1242 other
/// than the line feed.
fn holds_raw_control(text: &str) -> bool {
    text.chars().any(|c| {
        (c.is_control() && c != '\n')
            || matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1360_the_prompt_start_is_escaped() {
    let rows = [
        (
            "ESC",
            "say\u{1b}[2Jhi".to_owned(),
            "say\\u{1b}[2Jhi".to_owned(),
        ),
        (
            "U+202E",
            "abc\u{202e}def".to_owned(),
            "abc\\u{202e}def".to_owned(),
        ),
        (
            "a character at the cut point",
            format!("{}\u{1b}xyz", "a".repeat(49)),
            format!("{}\\u{{1b}}...", "a".repeat(49)),
        ),
    ];
    for (value, text, start) in rows {
        let (_, out) = list_one("text", prompted(text)).await;
        let first = out.stdout.lines().next().unwrap();
        assert!(
            first.ends_with(&format!("1 turn  {start}")),
            "{value}: {first:?}"
        );
        assert!(!holds_raw_control(&out.stdout), "{value}: {:?}", out.stdout);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1361_session_records_in_json_formats() {
    for format in ["json", "jsonl"] {
        let (s1, s2, s3) = (
            SessionId::new_random(),
            SessionId::new_random(),
            SessionId::new_random(),
        );
        let (out, requests) = run(move |cli, home| {
            let mut body = vec![prompt(s1, "fix the build"), response(s1, "R1")];
            body.extend(exchanges(s1, 2).into_iter().skip(2));
            session_at(home, s1, body, utc(2026, 12, 3, 9, 30, 0));
            session_at(
                home,
                s2,
                vec![prompt(s2, "say\u{1b}hi"), response(s2, "R")],
                utc(2026, 12, 2, 8, 0, 0),
            );
            session_at(home, s3, vec![], utc(2026, 12, 1, 7, 15, 45));
            cli.args(["--list-sessions", "--output-format", format])
        })
        .await;
        ok_and_no_request(&out, &requests);
        let recs = records(&out);
        assert_eq!(recs.len(), 3, "{format}");
        assert_eq!(
            recs[0],
            json!({"session_id": s1.to_string(), "modified": "2026-12-03T09:30:00Z", "turns": 2, "first_prompt": "fix the build"})
        );
        assert_eq!(
            recs[1],
            json!({"session_id": s2.to_string(), "modified": "2026-12-02T08:00:00Z", "turns": 1, "first_prompt": "say\u{1b}hi"})
        );
        let second = out.stdout.lines().nth(1).unwrap();
        assert!(second.contains("\\u001b"), "{format}: {second}");
        assert!(
            !second.contains('\u{1b}') && !second.contains("\\u{1b}"),
            "{format}: {second}"
        );
        assert_eq!(
            recs[2],
            json!({"session_id": s3.to_string(), "modified": "2026-12-01T07:15:45Z", "turns": 0, "first_prompt": ""})
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1378_the_first_prompt_of_a_record_is_the_cut_prompt_start() {
    let a50 = "a".repeat(50);
    let rows: [(&str, &'static str, String, String); 7] = [
        ("51 characters", "json", "a".repeat(51), format!("{a50}...")),
        (
            "51 characters",
            "jsonl",
            "a".repeat(51),
            format!("{a50}..."),
        ),
        ("50 characters", "json", a50.clone(), a50.clone()),
        (
            "51 two-byte characters",
            "jsonl",
            "é".repeat(51),
            format!("{}...", "é".repeat(50)),
        ),
        (
            "white space trimmed and folded, then cut",
            "json",
            format!("  \tfix\n\nthe   build {}", "b".repeat(50)),
            format!("fix the build {}...", "b".repeat(36)),
        ),
        (
            "white space only",
            "json",
            " \t\n".to_owned(),
            String::new(),
        ),
        (
            "a control character at the cut point",
            "jsonl",
            format!("{}\u{1b}xyz", "a".repeat(49)),
            format!("{}\u{1b}...", "a".repeat(49)),
        ),
    ];
    for (case, format, text, first_prompt) in rows {
        let (s1, out) = list_one(format, prompted(text)).await;
        let recs = records(&out);
        assert_eq!(recs.len(), 1, "{case}");
        assert_eq!(
            recs[0],
            json!({"session_id": s1.to_string(), "modified": "2026-12-03T09:30:00Z", "turns": 1, "first_prompt": first_prompt}),
            "{case} ({format})"
        );
        assert!(!out.stdout.contains("\\u{1b}"), "{case}");
    }
}

// C001-REQ-1261 to C001-REQ-1265.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1362_empty_list() {
    for case in [
        "no storage directory",
        "only another folder",
        "empty sessions directory",
    ] {
        let (out, _) = run(move |cli, home| {
            match case {
                "only another folder" => {
                    let other = home.join("other");
                    std::fs::create_dir_all(&other).unwrap();
                    let s4 = SessionId::new_random();
                    write_transcript(&storage(home), &other, s4, &exchanges(s4, 1));
                }
                "empty sessions directory" => {
                    let _ = sessions_dir(&storage(home), &repo(home));
                }
                _ => {}
            }
            cli.arg("--list-sessions")
        })
        .await;
        assert_eq!(out.exit.code, Some(0), "{case}: {out:?}");
        assert!(
            out.stdout.is_empty() && out.stderr.is_empty(),
            "{case}: {out:?}"
        );
        if case == "no storage directory" {
            assert!(
                !storage(out.home()).exists(),
                "{case}: the run created the storage"
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1363_conflicting_arguments_are_usage_errors() {
    let rows: [(&str, &[&str]); 5] = [
        ("[PROMPT]", &["Say hello"]),
        ("[PROMPT]", &[""]),
        ("--continue", &["--continue"]),
        ("--resume", &["--resume", "S1"]),
        ("--interactive", &["--interactive"]),
    ];
    for (other, args) in rows {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let (out, requests) = run(move |cli, home| {
            let s1 = SessionId::new_random();
            one(home, s1);
            let args = args
                .into_iter()
                .map(|a| if a == "S1" { s1.to_string() } else { a });
            cli.pty_capture(CAPTURE).arg("--list-sessions").args(args)
        })
        .await;
        assert_eq!(out.exit.code, Some(U), "{other}: {out:?}");
        // In the pty capture mode the terminal transcript holds standard error.
        assert!(
            out.terminal.contains("--list-sessions") && out.terminal.contains(other),
            "{other}: {:?}",
            out.terminal
        );
        assert!(out.stdout.is_empty(), "{other}: {out:?}");
        assert!(requests.is_empty(), "{other}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1364_a_listing_needs_no_credential_and_checks_no_url() {
    for case in ["no credential", "invalid base URL", "invalid proxy"] {
        let s1 = SessionId::new_random();
        let (out, requests) = run(move |cli, home| {
            one(home, s1);
            let cli = cli.arg("--list-sessions");
            match case {
                "no credential" => cli
                    .env_remove("ANTHROPIC_API_KEY")
                    .env_remove("ANTHROPIC_AUTH_TOKEN"),
                "invalid base URL" => cli.env("ANTHROPIC_BASE_URL", "not a url"),
                _ => cli
                    .env("HTTPS_PROXY", "proxy.local:3128")
                    .env_remove("HTTP_PROXY")
                    .env_remove("http_proxy"),
            }
        })
        .await;
        ok_and_no_request(&out, &requests);
        one_line_for(&out, s1);
        assert!(out.stderr.is_empty(), "{case}: {}", out.stderr);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1365_no_trust_question_and_no_settings_file_read() {
    let s1 = SessionId::new_random();
    let (out, _) = run(move |cli, home| {
        one(home, s1);
        let claude = repo(home).join(".claude");
        std::fs::create_dir_all(&claude).unwrap();
        std::fs::write(claude.join("settings.json"), r#"{"env": {"FOO": "bar"}}"#).unwrap();
        std::fs::write(storage(home).join("settings.json"), "{ not json").unwrap();
        cli.pty_capture(CAPTURE).arg("--list-sessions")
    })
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(
        !out.terminal.contains("Trust this folder?"),
        "{:?}",
        out.terminal
    );
    assert!(!out.terminal.contains("warning:"), "{:?}", out.terminal);
    one_line_for(&out, s1);
    let canonical = oxigent_it::session_files::canonical(&repo(out.home()));
    for entry in std::fs::read_dir(storage(out.home())).unwrap().flatten() {
        if entry.path().is_file() && entry.file_name().to_string_lossy().contains("trust") {
            let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
            assert!(
                !text.contains(&canonical),
                "a trust record names the folder"
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1366_the_file_tree_under_home_is_unchanged() {
    for (case, format) in [
        ("fresh home", "text"),
        ("used storage", "text"),
        ("in json", "json"),
    ] {
        let mock = mock_api().await.unwrap();
        let url = mock.base_url();
        tokio::task::spawn_blocking(move || {
            let cli = CliRun::new(oxigent_binary());
            let home = cli.home().to_path_buf();
            match case {
                "used storage" => {
                    let (s1, s2) = (SessionId::new_random(), SessionId::new_random());
                    one(&home, s1);
                    one(&home, s2);
                    write_file(&storage(&home), &repo(&home), &format!("{s1}.lock"), b"");
                }
                "in json" => {
                    let s1 = SessionId::new_random();
                    write_transcript(&storage(&home), &repo(&home), s1, &exchanges(s1, 2));
                }
                _ => {}
            }
            // Standard output and standard error are captured in memory, outside <home>.
            let before = snapshot(&home);
            let out = cli
                .base_url(&url)
                .stdin(StdinMode::Closed)
                .args(["--list-sessions", "--output-format", format])
                .run(WAIT)
                .unwrap();
            assert_eq!(out.exit.code, Some(0), "{case}: {out:?}");
            assert_eq!(
                snapshot(&home),
                before,
                "{case}: the listing changed <home>"
            );
        })
        .await
        .unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1367_a_session_held_by_another_process_is_listed() {
    let mock = Arc::new(mock_api().await.unwrap());
    let url = mock.base_url();
    let shared = Arc::clone(&mock);
    tokio::task::spawn_blocking(move || {
        let mut holder: CliProcess = CliRun::new(oxigent_binary())
            .pty_capture(CAPTURE)
            .base_url(&url)
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        holder.type_line("Hello").unwrap();
        holder.wait_for_stdout("OK", WAIT).unwrap();
        let home = holder.home().to_path_buf();
        let listing = CliRun::new(oxigent_binary())
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .current_dir(repo(&home))
            .base_url(&url)
            .stdin(StdinMode::Closed)
            .arg("--list-sessions")
            .run(WAIT)
            .unwrap();
        assert_eq!(listing.exit.code, Some(0), "{listing:?}");
        assert!(holder.try_wait().unwrap().is_none(), "the holder ended");
        let lines: Vec<&str> = listing.stdout.lines().collect();
        assert_eq!(lines.len(), 1, "{listing:?}");
        assert!(lines[0].ends_with("1 turn  Hello"), "{}", lines[0]);
        let before = shared.requests().len();
        holder.type_line("More").unwrap();
        let deadline = std::time::Instant::now() + WAIT;
        while shared.requests().len() == before && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        let body = shared.requests().last().unwrap().body.to_string();
        assert!(body.contains("Hello") && body.contains("More"), "{body}");
        let _ = holder.close_stdin();
        holder.wait(WAIT).unwrap();
    })
    .await
    .unwrap();
}

#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1382_a_listing_opens_no_lock_file() {
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let home = cli.home().to_path_buf();
        let (s1, s2) = (SessionId::new_random(), SessionId::new_random());
        one(&home, s1);
        one(&home, s2);
        write_file(&storage(&home), &repo(&home), &format!("{s1}.lock"), b"");
        write_file(&storage(&home), &repo(&home), &format!("{s2}.lock"), b"");
        let watch = lock_watch::LockWatch::on(&sessions_dir(&storage(&home), &repo(&home)));
        let out = cli
            .base_url(&url)
            .stdin(StdinMode::Closed)
            .arg("--list-sessions")
            .run(WAIT)
            .unwrap();
        assert_eq!(out.exit.code, Some(0), "{out:?}");
        let mut firsts: Vec<String> = out.stdout.lines().map(|l| l[..36].to_owned()).collect();
        firsts.sort();
        let mut expected = vec![s1.to_string(), s2.to_string()];
        expected.sort();
        assert_eq!(firsts, expected);
        let locks: Vec<String> = watch
            .opened()
            .into_iter()
            .filter(|n| n.ends_with(".lock"))
            .collect();
        assert!(
            locks.is_empty(),
            "the listing opened a lock file: {locks:?}"
        );
    })
    .await
    .unwrap();
}

// C001-REQ-1266: unreadable transcripts and files that are no transcript.

/// C001-TS-1368 with S3 written by `write_s3`; `None` skips the row (mode 0000 as root).
async fn left_out(write_s3: fn(&Path, SessionId) -> Option<PathBuf>) {
    let (s1, s2, s3) = (
        SessionId::new_random(),
        SessionId::new_random(),
        SessionId::new_random(),
    );
    let path = Arc::new(std::sync::Mutex::new(None));
    let p = Arc::clone(&path);
    let (out, _) = run(move |cli, home| {
        one(home, s1);
        one(home, s2);
        *p.lock().unwrap() = write_s3(home, s3);
        cli.arg("--list-sessions")
    })
    .await;
    let Some(path) = path.lock().unwrap().clone() else {
        return;
    };
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let mut firsts: Vec<String> = out.stdout.lines().map(|l| l[..36].to_owned()).collect();
    firsts.sort();
    let mut expected = vec![s1.to_string(), s2.to_string()];
    expected.sort();
    assert_eq!(firsts, expected);
    warns_unreadable(&out.stderr, &path);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1368_an_unreadable_transcript_is_left_out_with_a_warning() {
    left_out(|home, s3| Some(not_json(home, s3))).await;
    left_out(|home, s3| {
        Some(write_transcript(
            &storage(home),
            &repo(home),
            s3,
            &[message(s3, "user", "prompt", json!(5))],
        ))
    })
    .await;
    #[cfg(unix)]
    left_out(|home, s3| {
        use std::os::unix::fs::PermissionsExt;
        let path = one(home, s3);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Root reads a mode-0000 file: the row is skipped then.
        std::fs::read(&path).is_err().then_some(path)
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1369_a_file_that_is_no_transcript_gives_no_warning() {
    let s3: SessionId = "33333333-3333-4333-8333-333333333333".parse().unwrap();
    for case in ["cut transcript", "empty", "message first"] {
        let s1 = SessionId::new_random();
        let (out, _) = run(move |cli, home| {
            one(home, s1);
            match case {
                "cut transcript" => {
                    Transcript::new(s3, exchanges(s3, 2))
                        .cut(&prompt(s3, "P3"))
                        .write(&storage(home), &repo(home));
                }
                "empty" => {
                    write_file(&storage(home), &repo(home), &format!("{s3}.jsonl"), b"");
                }
                _ => {
                    write_file(
                        &storage(home),
                        &repo(home),
                        &format!("{s3}.jsonl"),
                        &line(&prompt(s3, "P1")),
                    );
                }
            }
            cli.arg("--list-sessions")
        })
        .await;
        assert_eq!(out.exit.code, Some(0), "{case}: {out:?}");
        assert!(out.stderr.is_empty(), "{case}: {}", out.stderr);
        let lines: Vec<&str> = out.stdout.lines().collect();
        if case == "cut transcript" {
            assert_eq!(lines.len(), 2, "{case}: {out:?}");
            let line3 = lines
                .iter()
                .find(|l| l.starts_with(&s3.to_string()))
                .unwrap();
            assert!(line3.contains("2 turns"), "{line3}");
        } else {
            assert_eq!(lines.len(), 1, "{case}: {out:?}");
            assert!(lines[0].starts_with(&s1.to_string()), "{case}");
        }
    }
}

// C001-REQ-1267: the working directory.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1370_the_working_directory_flag_names_no_directory() {
    for case in ["does-not-exist", "notes.txt"] {
        let prepare = move |home: &Path| {
            std::fs::write(home.join("notes.txt"), "notes").unwrap();
            home.join(case)
        };
        let (recorded, _) = run(move |cli, home| {
            let dir = prepare(home);
            cli.args(["Say hello", "--cwd"]).arg(dir)
        })
        .await;
        let (out, requests) = run(move |cli, home| {
            one(home, SessionId::new_random());
            let dir = prepare(home);
            cli.args(["--list-sessions", "--cwd"]).arg(dir)
        })
        .await;
        assert_eq!(recorded.exit.code, Some(U), "{recorded:?}");
        assert_eq!(out.exit.code, recorded.exit.code, "{case}: {out:?}");
        // The two runs have different homes: compare with the home part replaced.
        let norm = |o: &CliOutput| o.stderr.replace(&o.home().display().to_string(), "<home>");
        assert_eq!(norm(&out), norm(&recorded), "{case}");
        assert!(out.stderr.contains(case), "{case}: {}", out.stderr);
        assert!(out.stdout.is_empty(), "{case}");
        assert!(requests.is_empty(), "{case}");
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_ts_1380_a_removed_current_directory_ends_with_err_cfg_004() {
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        // The harness runs `sh`, whose script plays the shell of the scenario: in <home>/gone it
        // removes that directory, then starts the binary there.
        let shell = CliRun::new("sh");
        let home = shell.home().to_path_buf();
        one(&home, SessionId::new_random());
        let gone = home.join("gone");
        std::fs::create_dir_all(&gone).unwrap();
        let script = format!(
            "cd '{g}' && rmdir '{g}' && exec '{b}' --list-sessions",
            g = gone.display(),
            b = oxigent_binary().display()
        );
        shell
            .base_url(&url)
            .stdin(StdinMode::Closed)
            .args(["-c", &script])
            .current_dir(&home)
            .run(WAIT)
            .unwrap()
    })
    .await
    .unwrap();
    let requests = mock.requests();
    assert_eq!(out.exit.code, Some(3), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    let line = out
        .stderr
        .strip_suffix('\n')
        .unwrap_or_else(|| panic!("{:?}", out.stderr));
    assert!(!line.contains('\n'), "one line only: {:?}", out.stderr);
    let path = line
        .strip_prefix("error: cwd: ")
        .and_then(|l| l.strip_suffix(" does not exist or is not a directory (ERR-CFG-004)"))
        .unwrap_or_else(|| panic!("{:?}", out.stderr));
    if cfg!(target_os = "linux") {
        assert_eq!(path, ".");
    } else {
        assert!(path == "." || path.ends_with("/gone"), "{path}");
    }
    assert!(!out.home().join("gone").exists());
    assert!(requests.is_empty());
}

// C001-NFR-011: the two listing runs of the revised method (C001-TC-121).

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_list_sessions_nfr011_listing_records_validate_against_c001_if_016() {
    let mock = mock_api().await.unwrap();
    mock.push(Response::sse(&text_response("msg_s", "Scripted answer.")));
    let url = mock.base_url();
    let counted = tokio::task::spawn_blocking(move || {
        // The scripted run of the method leaves a session in <home>/repo.
        let scripted = CliRun::new(oxigent_binary())
            .base_url(&url)
            .stdin(StdinMode::Closed)
            .args(["Scripted run", "--output-format", "json"])
            .run(WAIT)
            .unwrap();
        assert_eq!(scripted.exit.code, Some(0), "{scripted:?}");
        let home = scripted.home().to_path_buf();
        let (empty, control) = (SessionId::new_random(), SessionId::new_random());
        write_transcript(&storage(&home), &repo(&home), empty, &[]);
        let long = format!("start\u{1b}[2J{}", "x".repeat(60));
        write_transcript(
            &storage(&home),
            &repo(&home),
            control,
            &[prompt(control, &long), response(control, "R")],
        );
        std::fs::create_dir_all(home.join("empty-folder")).unwrap();
        let mut counted = 0;
        for (dir, expected) in [(repo(&home), 3), (home.join("empty-folder"), 0)] {
            for format in ["json", "jsonl"] {
                let out = CliRun::in_home_of(oxigent_binary(), &scripted)
                    .base_url(&url)
                    .stdin(StdinMode::Closed)
                    .current_dir(&dir)
                    .args(["--list-sessions", "--output-format", format])
                    .run(WAIT)
                    .unwrap();
                assert_eq!(out.exit.code, Some(0), "{format}: {out:?}");
                let recs = records(&out);
                assert_eq!(recs.len(), expected, "{format} in {}", dir.display());
                counted += recs.len();
            }
        }
        counted
    })
    .await
    .unwrap();
    println!("C001-NFR-011 listing runs: {counted} records validated against {SCHEMA}");
    assert_eq!(counted, 6);
}
