//! C001-TC-118 (C001-T-140): `oxigent::recent_exchanges`, C001-TS-0958 to C001-TS-0969 and
//! C001-TS-0976.
//!
//! CAP-09 conventions as in `session_list.rs`: scenario directories under the test's temporary
//! directory, the storage directory as the `storage_dir` option, the `@unix` examples under
//! `#[cfg(unix)]`, skipped when the test runs as root.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};

use futures_util::StreamExt;
use oxigent::{
    Error, Exchange, Message, Options, RecordedToolCall, SessionId, SystemMessage, list_sessions,
    query, recent_exchanges,
};
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_it::session_files::{
    Transcript, exchanges, image, line, message, prompt, record, response, session_start, text,
    tool_use, user, write_file, write_transcript,
};
use oxigent_it::sink::RecordingSink;
use serde_json::{Value, json};
use support::{scrubbed, temp_dir, text_response};

const MISSING: &str = "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b";

struct Dirs {
    root: PathBuf,
    storage: PathBuf,
}

impl Dirs {
    fn new(name: &str) -> Self {
        let root = temp_dir(name);
        let storage = root.join("home").join("u").join(".oxigent");
        Self { root, storage }
    }

    fn cwd(&self, rel: &str) -> PathBuf {
        let dir = self.root.join(rel);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        #[cfg(unix)]
        restore_modes(&self.root);
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[cfg(unix)]
fn restore_modes(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700));
        if path.is_dir() {
            restore_modes(&path);
        }
    }
}

#[cfg(unix)]
fn mode_0000(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).unwrap();
    let blocked = if path.is_dir() {
        std::fs::read_dir(path).is_err()
    } else {
        std::fs::read(path).is_err()
    };
    if !blocked {
        eprintln!("running as root: mode 0000 blocks nothing, the @unix example is skipped");
    }
    blocked
}

fn options(cwd: &Path, storage: &Path) -> Options {
    Options::builder()
        .cwd(cwd)
        .storage_dir(storage)
        .diagnostics(RecordingSink::new())
        .build()
        .unwrap()
}

async fn read(cwd: &Path, storage: &Path, session: SessionId, limit: usize) -> Vec<Exchange> {
    recent_exchanges(&options(cwd, storage), &session, limit)
        .await
        .unwrap()
}

/// The exchange `P<k>`/`R<k>` as `recent_exchanges` returns it.
fn pr(exchange: &Exchange) -> (String, usize, Option<String>) {
    (
        exchange.prompt.clone(),
        exchange.tool_calls.len(),
        exchange.reply.clone(),
    )
}

fn expected(ks: &[usize]) -> Vec<(String, usize, Option<String>)> {
    ks.iter()
        .map(|k| (format!("P{k}"), 0, Some(format!("R{k}"))))
        .collect()
}

fn calls(exchange: &Exchange) -> Vec<(String, Value)> {
    exchange
        .tool_calls
        .iter()
        .map(|c: &RecordedToolCall| (c.name.clone(), c.input.clone()))
        .collect()
}

/// Whether any field of `exchange` holds `needle`.
fn holds(exchange: &Exchange, needle: &str) -> bool {
    exchange.prompt.contains(needle)
        || exchange
            .reply
            .as_deref()
            .is_some_and(|r| r.contains(needle))
        || exchange
            .tool_calls
            .iter()
            .any(|c| c.name.contains(needle) || c.input.to_string().contains(needle))
}

#[tokio::test]
async fn ts_0958_the_last_n_exchanges_with_the_limit() {
    let cases: [(usize, usize, &[usize]); 7] = [
        (5, 3, &[3, 4, 5]),
        (5, 1, &[5]),
        (5, 5, &[1, 2, 3, 4, 5]),
        (5, 6, &[1, 2, 3, 4, 5]),
        (5, 0, &[]),
        (0, 3, &[]),
        (2, usize::MAX, &[1, 2]),
    ];
    for (n, limit, ks) in cases {
        let d = Dirs::new("ts0958");
        let proj = d.cwd("work/proj");
        let s1 = SessionId::new_random();
        write_transcript(&d.storage, &proj, s1, &exchanges(s1, n));
        let got: Vec<_> = read(&proj, &d.storage, s1, limit)
            .await
            .iter()
            .map(pr)
            .collect();
        assert_eq!(got, expected(ks), "n {n}, limit {limit}");
    }
}

#[tokio::test]
async fn ts_0959_the_transcript_of_a_session_of_another_working_directory_is_found() {
    let d = Dirs::new("ts0959");
    let (a, b) = (d.cwd("work/a"), d.cwd("work/b"));
    let t = SessionId::new_random();
    write_transcript(&d.storage, &a, t, &exchanges(t, 2));
    let got: Vec<_> = read(&b, &d.storage, t, 3).await.iter().map(pr).collect();
    assert_eq!(got, expected(&[1, 2]));
}

#[tokio::test]
async fn ts_0960_the_project_of_the_cwd_option_is_searched_first() {
    let d = Dirs::new("ts0960");
    let (a, b) = (d.cwd("work/a"), d.cwd("work/b"));
    let s1 = SessionId::new_random();
    write_transcript(
        &d.storage,
        &a,
        s1,
        &[prompt(s1, "A-PROMPT"), response(s1, "R1")],
    );
    write_transcript(
        &d.storage,
        &b,
        s1,
        &[prompt(s1, "B-PROMPT"), response(s1, "R1")],
    );
    for (cwd, expected) in [(&a, "A-PROMPT"), (&b, "B-PROMPT")] {
        let got = read(cwd, &d.storage, s1, 3).await;
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].prompt, expected, "{}", cwd.display());
    }
}

#[tokio::test]
async fn ts_0961_exchanges_before_a_compaction_count() {
    let d = Dirs::new("ts0961");
    let proj = d.cwd("work/proj");
    let s1 = SessionId::new_random();
    let mut body = exchanges(s1, 3);
    body.push(record(
        "compaction",
        s1,
        json!({"boundary_uuid": SessionId::new_random().to_string(), "trigger": "auto",
            "pre_tokens": 100, "summary": "SUMMARY-TEXT"}),
    ));
    body.extend(oxigent_it::session_files::exchange(s1, 4));
    write_transcript(&d.storage, &proj, s1, &body);
    let entries = list_sessions(&options(&proj, &d.storage)).await.unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].turns, 4);
    assert_eq!(entries[0].first_prompt, "P1");
    let got = read(&proj, &d.storage, s1, 3).await;
    assert_eq!(got.iter().map(pr).collect::<Vec<_>>(), expected(&[2, 3, 4]));
    assert!(!got.iter().any(|e| holds(e, "SUMMARY-TEXT")));
}

#[tokio::test]
async fn ts_0962_the_records_copied_into_a_fork_count_as_the_forks_own() {
    let d = Dirs::new("ts0962");
    let proj = d.cwd("work/proj");
    let s1 = SessionId::new_random();
    write_transcript(&d.storage, &proj, s1, &exchanges(s1, 2));
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_r3", "R3")));
    let options_fork = scrubbed("session-exchanges")
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .cwd(&proj)
        .storage_dir(&d.storage)
        .persist_session(true)
        .resume(s1.to_string())
        .fork_session(true)
        .build()
        .unwrap();
    let mut stream = query("P3".to_owned(), options_fork);
    let mut fork = None;
    while let Some(item) = stream.next().await {
        if let Message::System(SystemMessage::Init(init)) = item.unwrap() {
            fork = Some(init.session_id);
        }
    }
    let f = fork.expect("an init message");
    assert_ne!(f, s1);
    let entries = list_sessions(&options(&proj, &d.storage)).await.unwrap();
    let entry = |id: SessionId| entries.iter().find(|e| e.session_id == id).unwrap();
    assert_eq!((entry(f).turns, entry(f).first_prompt.as_str()), (3, "P1"));
    assert_eq!(
        (entry(s1).turns, entry(s1).first_prompt.as_str()),
        (2, "P1")
    );
    let got: Vec<_> = read(&proj, &d.storage, f, 3).await.iter().map(pr).collect();
    assert_eq!(got, expected(&[1, 2, 3]));
}

#[tokio::test]
async fn ts_0963_a_turn_ended_before_its_first_response_counts_once_its_prompt_is_recorded() {
    let d = Dirs::new("ts0963");
    let proj = d.cwd("work/proj");
    let s1 = SessionId::new_random();
    let mut body = exchanges(s1, 1);
    body.push(prompt(s1, "P2"));
    write_transcript(&d.storage, &proj, s1, &body);
    let entries = list_sessions(&options(&proj, &d.storage)).await.unwrap();
    assert_eq!(entries[0].turns, 2);
    let got: Vec<_> = read(&proj, &d.storage, s1, 3)
        .await
        .iter()
        .map(pr)
        .collect();
    assert_eq!(
        got,
        [
            ("P1".to_owned(), 0, Some("R1".to_owned())),
            ("P2".to_owned(), 0, None)
        ]
    );
}

#[tokio::test]
async fn ts_0964_an_exchange_with_tool_calls_in_two_responses() {
    let d = Dirs::new("ts0964");
    let proj = d.cwd("work/proj");
    let s1 = SessionId::new_random();
    let body = vec![
        message(
            s1,
            "user",
            "prompt",
            json!([text("Read"), image(), text("notes")]),
        ),
        message(
            s1,
            "assistant",
            "response",
            json!([
                text("Let me look."),
                tool_use("Read", json!({"file_path": "notes.txt"}))
            ]),
        ),
        user(s1, "tool_results", "buy milk"),
        message(
            s1,
            "assistant",
            "response",
            json!([
                tool_use("Bash", json!({"command": "wc -l notes.txt"})),
                tool_use("Grep", json!({"pattern": "milk"}))
            ]),
        ),
        message(
            s1,
            "user",
            "tool_results",
            json!([text("1 notes.txt"), text("notes.txt")]),
        ),
        message(
            s1,
            "assistant",
            "response",
            json!([text("Done"), text(".")]),
        ),
    ];
    write_transcript(&d.storage, &proj, s1, &body);
    let got = read(&proj, &d.storage, s1, 3).await;
    assert_eq!(got.len(), 1);
    let exchange = &got[0];
    assert_eq!(exchange.prompt, "Read\nnotes");
    assert_eq!(
        calls(exchange),
        [
            ("Read".to_owned(), json!({"file_path": "notes.txt"})),
            ("Bash".to_owned(), json!({"command": "wc -l notes.txt"})),
            ("Grep".to_owned(), json!({"pattern": "milk"})),
        ]
    );
    assert_eq!(exchange.reply.as_deref(), Some("Done."));
    for absent in ["buy milk", "1 notes.txt", "Let me look."] {
        assert!(!holds(exchange, absent), "{absent}");
    }
}

#[tokio::test]
async fn ts_0965_an_exchange_whose_records_are_of_several_origins() {
    let interrupted = "The tool call was interrupted and did not complete.";
    type Body = fn(SessionId) -> Vec<Value>;
    /// Case, records, prompt, tool calls, reply, texts absent from every field.
    type Case<'a> = (
        &'a str,
        Body,
        &'a str,
        Vec<(&'a str, Value)>,
        Option<&'a str>,
        &'a [&'a str],
    );
    let cases: [Case<'_>; 3] = [
        (
            "a prompt alone",
            |s| vec![user(s, "context", "CTX-BEFORE"), prompt(s, "Hello")],
            "Hello",
            vec![],
            None,
            &["CTX-BEFORE"],
        ),
        (
            "an interrupted call after the last response",
            |s| {
                vec![
                    prompt(s, "Run it"),
                    message(
                        s,
                        "assistant",
                        "response",
                        json!([
                            text("Let me check."),
                            tool_use("Read", json!({"file_path": "a.txt"}))
                        ]),
                    ),
                    user(s, "tool_results", "a"),
                    message(
                        s,
                        "assistant",
                        "response",
                        json!([tool_use("Bash", json!({"command": "sleep 60"}))]),
                    ),
                    user(
                        s,
                        "interrupted",
                        "The tool call was interrupted and did not complete.",
                    ),
                ]
            },
            "Run it",
            vec![
                ("Read", json!({"file_path": "a.txt"})),
                ("Bash", json!({"command": "sleep 60"})),
            ],
            None,
            &["Let me check.", interrupted],
        ),
        (
            "a context message",
            |s| {
                vec![
                    prompt(s, "Next"),
                    user(s, "context", "CONTEXT-TEXT"),
                    response(s, "Fine."),
                ]
            },
            "Next",
            vec![],
            Some("Fine."),
            &["CONTEXT-TEXT"],
        ),
    ];
    for (case, body, prompt_text, tool_calls, reply, absent) in cases {
        let d = Dirs::new("ts0965");
        let proj = d.cwd("work/proj");
        let s1 = SessionId::new_random();
        write_transcript(&d.storage, &proj, s1, &body(s1));
        let got = read(&proj, &d.storage, s1, 3).await;
        assert_eq!(got.len(), 1, "{case}");
        assert_eq!(got[0].prompt, prompt_text, "{case}");
        let want: Vec<(String, Value)> = tool_calls
            .into_iter()
            .map(|(n, i)| (n.to_owned(), i))
            .collect();
        assert_eq!(calls(&got[0]), want, "{case}");
        assert_eq!(got[0].reply.as_deref(), reply, "{case}");
        for needle in absent {
            assert!(!holds(&got[0], needle), "{case}: {needle}");
        }
    }
}

#[tokio::test]
async fn ts_0966_long_texts_and_control_characters_are_returned_whole_and_unchanged() {
    let d = Dirs::new("ts0966");
    let proj = d.cwd("work/proj");
    let s1 = SessionId::new_random();
    let lines: Vec<String> = (1..=250)
        .map(|k| format!("{:x<40}", format!("line {k:03}")))
        .collect();
    let prompt_text = format!("{}\u{1b}[2J", lines.join("\n"));
    let reply_text = format!("{}\u{202e}txt", "y".repeat(5000));
    write_transcript(
        &d.storage,
        &proj,
        s1,
        &[prompt(s1, &prompt_text), response(s1, &reply_text)],
    );
    let got = read(&proj, &d.storage, s1, 3).await;
    assert_eq!(got[0].prompt, prompt_text);
    assert_eq!(got[0].reply.as_deref(), Some(reply_text.as_str()));
}

/// The ERR-SES-001 check of C001-TS-0967 and C001-TS-0976 for the ID `MISSING`.
async fn not_found(cwd: &Path, storage: &Path) {
    let missing: SessionId = MISSING.parse().unwrap();
    match recent_exchanges(&options(cwd, storage), &missing, 3).await {
        Err(e @ Error::SessionNotFound { .. }) => {
            assert_eq!(e.code(), "ERR-SES-001");
            assert_eq!(e.to_string(), format!("session {MISSING} not found"));
        }
        other => panic!("session-not-found expected, no storage error: {other:?}"),
    }
}

#[tokio::test]
async fn ts_0967_no_transcript_for_the_id() {
    let cases = [
        "no file of that name",
        "an empty file",
        "a first line that is no session_start",
        "a cut session_start line",
    ];
    for case in cases {
        let d = Dirs::new("ts0967");
        let proj = d.cwd("work/proj");
        let s1 = SessionId::new_random();
        write_transcript(&d.storage, &proj, s1, &exchanges(s1, 1));
        let missing: SessionId = MISSING.parse().unwrap();
        let name = format!("{MISSING}.jsonl");
        match case {
            "an empty file" => {
                write_file(&d.storage, &proj, &name, b"");
            }
            "a first line that is no session_start" => {
                write_file(
                    &d.storage,
                    &d.cwd("work/a"),
                    &name,
                    &line(&prompt(missing, "P1")),
                );
            }
            "a cut session_start line" => {
                let mut cut = line(&session_start(missing, "/work/proj"));
                cut.pop();
                write_file(&d.storage, &proj, &name, &cut);
            }
            _ => {}
        }
        not_found(&proj, &d.storage).await;
    }
}

#[cfg(unix)]
#[tokio::test]
async fn ts_0967_a_project_directory_that_cannot_be_read() {
    let d = Dirs::new("ts0967u");
    let (proj, a) = (d.cwd("work/proj"), d.cwd("work/a"));
    let missing: SessionId = MISSING.parse().unwrap();
    let path = write_transcript(&d.storage, &a, missing, &exchanges(missing, 1));
    if !mode_0000(path.parent().unwrap().parent().unwrap()) {
        return;
    }
    not_found(&proj, &d.storage).await;
}

#[tokio::test]
async fn ts_0976_no_storage_directory_yet() {
    let d = Dirs::new("ts0976");
    let proj = d.cwd("work/proj");
    assert!(!d.storage.exists());
    not_found(&proj, &d.storage).await;
    assert!(
        !d.storage.exists(),
        "the call created the storage directory"
    );
}

/// The ERR-SES-004 check of C001-TS-0968.
async fn unreadable(write_s1: impl FnOnce(&Path, &Path, SessionId) -> bool) {
    let d = Dirs::new("ts0968");
    let proj = d.cwd("work/proj");
    let s1 = SessionId::new_random();
    if !write_s1(&d.storage, &proj, s1) {
        return;
    }
    match recent_exchanges(&options(&proj, &d.storage), &s1, 3).await {
        Err(e @ Error::TranscriptUnreadable { .. }) => {
            assert_eq!(e.code(), "ERR-SES-004");
            let text = e.to_string();
            let rest = text.strip_prefix("transcript ").unwrap();
            let (path, reason) = rest.split_once(" is unreadable: ").unwrap();
            assert!(path.ends_with(&format!("{s1}.jsonl")), "{path}");
            assert!(!reason.is_empty());
        }
        other => panic!("transcript-unreadable expected: {other:?}"),
    }
}

#[tokio::test]
async fn ts_0968_an_invalid_line_makes_the_transcript_unreadable() {
    unreadable(|storage, cwd, s1| {
        let mut bytes = line(&session_start(
            s1,
            &oxigent_it::session_files::canonical(cwd),
        ));
        bytes.extend(b"not json\n");
        for r in exchanges(s1, 2) {
            bytes.extend(line(&r));
        }
        write_file(storage, cwd, &format!("{s1}.jsonl"), &bytes);
        true
    })
    .await;
}

#[tokio::test]
async fn ts_0968_a_prompt_whose_content_is_a_number_makes_the_transcript_unreadable() {
    unreadable(|storage, cwd, s1| {
        let mut body = exchanges(s1, 2);
        body.push(message(s1, "user", "prompt", json!(5)));
        write_transcript(storage, cwd, s1, &body);
        true
    })
    .await;
}

#[cfg(unix)]
#[tokio::test]
async fn ts_0968_a_transcript_with_mode_0000_is_unreadable() {
    unreadable(|storage, cwd, s1| {
        let path = write_transcript(storage, cwd, s1, &exchanges(s1, 2));
        mode_0000(&path)
    })
    .await;
}

#[tokio::test]
async fn ts_0969_cut_final_line_and_unknown_kind_are_read_without_an_error() {
    for case in ["a cut final prompt", "a record of an unknown kind"] {
        let d = Dirs::new("ts0969");
        let proj = d.cwd("work/proj");
        let s1 = SessionId::new_random();
        if case == "a cut final prompt" {
            Transcript::new(s1, exchanges(s1, 2))
                .cut(&prompt(s1, "P3"))
                .write(&d.storage, &proj);
        } else {
            let mut body = exchanges(s1, 1);
            body.push(json!({"v": 1, "kind": "future_kind"}));
            body.extend(exchanges(s1, 2).into_iter().skip(2));
            write_transcript(&d.storage, &proj, s1, &body);
        }
        let got: Vec<_> = read(&proj, &d.storage, s1, 3)
            .await
            .iter()
            .map(pr)
            .collect();
        assert_eq!(got, expected(&[1, 2]), "{case}");
    }
}
