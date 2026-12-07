//! C001-TC-117 (C001-T-140): `oxigent::list_sessions`, C001-TS-0949 to C001-TS-0957.
//!
//! CAP-09 conventions: the scenario directories ("/work/proj", "/home/u/.oxigent") live under the
//! test's temporary directory; the storage directory is given as the `storage_dir` option; the
//! test process's environment is not changed; modification times are whole seconds. The `@unix`
//! examples run under `#[cfg(unix)]` and are skipped when the test runs as root (mode 0000 does not
//! stop root).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use futures_util::StreamExt;
use oxigent::{
    DiagnosticLevel, Message, Options, OptionsBuilder, SessionId, SessionSummary, SystemMessage,
    list_sessions, query,
};
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_it::session_files::{
    Transcript, exchanges, image, line, message, prompt, record, response, session_start,
    set_modified, text, user, utc, write_file, write_transcript,
};
use oxigent_it::sink::RecordingSink;
use serde_json::json;
use support::{scrubbed, temp_dir, text_response};

const SA: &str = "11111111-1111-4111-8111-111111111111";
const SB: &str = "22222222-2222-4222-8222-222222222222";

/// A root holding the scenario's working directories and its storage directory.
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

    /// The working directory `rel` ("work/proj"), created.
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

/// Gives every directory and file under `dir` its owner's permissions back (mode 0000 fixtures).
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

/// Sets `path` to mode 0000; false when the test runs as root, where the mode stops nothing.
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

fn options(cwd: &Path, storage: &Path, sink: &RecordingSink) -> Options {
    Options::builder()
        .cwd(cwd)
        .storage_dir(storage)
        .diagnostics(sink.clone())
        .build()
        .unwrap()
}

async fn listed(cwd: &Path, storage: &Path, sink: &RecordingSink) -> Vec<SessionSummary> {
    list_sessions(&options(cwd, storage, sink)).await.unwrap()
}

fn ids(entries: &[SessionSummary]) -> Vec<SessionId> {
    entries.iter().map(|e| e.session_id).collect()
}

fn id(text: &str) -> SessionId {
    text.parse().unwrap()
}

fn one_exchange(storage: &Path, cwd: &Path, session: SessionId, at: Option<SystemTime>) -> PathBuf {
    let transcript = Transcript::new(session, exchanges(session, 1));
    match at {
        Some(at) => transcript.modified(at),
        None => transcript,
    }
    .write(storage, cwd)
}

fn mock_builder(api: &MockApi, cwd: &Path, storage: &Path) -> OptionsBuilder {
    scrubbed("session-list")
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .cwd(cwd)
        .storage_dir(storage)
        .persist_session(true)
}

/// The session ID of a query's init message, after its stream ended.
async fn run_init_id(prompt: &str, options: Options) -> SessionId {
    let mut stream = query(prompt.to_owned(), options);
    let mut first = None;
    while let Some(item) = stream.next().await {
        let message = item.unwrap();
        if first.is_none() {
            first = Some(message);
        }
    }
    match first {
        Some(Message::System(SystemMessage::Init(init))) => init.session_id,
        other => panic!("init first: {other:?}"),
    }
}

#[tokio::test]
async fn ts_0949_sessions_of_the_directory_newest_first() {
    let d = Dirs::new("ts0949");
    let (proj, other) = (d.cwd("work/proj"), d.cwd("work/other"));
    let (sa, sb, sc, so) = (
        id(SA),
        id(SB),
        SessionId::new_random(),
        SessionId::new_random(),
    );
    let newest = utc(2026, 12, 3, 9, 30, 0);
    one_exchange(&d.storage, &proj, sa, Some(newest));
    one_exchange(&d.storage, &proj, sb, Some(newest));
    one_exchange(&d.storage, &proj, sc, Some(utc(2026, 12, 2, 9, 30, 0)));
    one_exchange(&d.storage, &other, so, Some(utc(2026, 12, 4, 9, 30, 0)));
    let sink = RecordingSink::new();
    let entries = listed(&proj, &d.storage, &sink).await;
    assert_eq!(ids(&entries), [sb, sa, sc]);
    assert!(!ids(&entries).contains(&so));
    assert!(sink.records().is_empty(), "{:?}", sink.records());
}

#[tokio::test]
async fn ts_0950_the_first_entry_is_the_session_that_a_continue_resumes() {
    let d = Dirs::new("ts0950");
    let proj = d.cwd("work/proj");
    let (sa, sb) = (SessionId::new_random(), SessionId::new_random());
    one_exchange(&d.storage, &proj, sa, Some(utc(2026, 12, 2, 10, 0, 0)));
    one_exchange(&d.storage, &proj, sb, Some(utc(2026, 12, 2, 11, 0, 0)));
    let entries = listed(&proj, &d.storage, &RecordingSink::new()).await;
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].session_id, sb);
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_ok", "OK")));
    let options = mock_builder(&api, &proj, &d.storage)
        .continue_session(true)
        .build()
        .unwrap();
    assert_eq!(run_init_id("next", options).await, sb);
}

#[tokio::test]
async fn ts_0951_every_spelling_of_the_working_directory_lists_the_same_sessions() {
    let d = Dirs::new("ts0951");
    let proj = d.cwd("work/proj");
    d.cwd("work/proj/sub");
    let (s1, s2) = (SessionId::new_random(), SessionId::new_random());
    one_exchange(&d.storage, &proj, s1, None);
    one_exchange(&d.storage, &proj, s2, None);
    #[cfg_attr(not(unix), allow(unused_mut))] // the symbolic-link example is @unix
    let mut spellings = vec![
        (
            "a trailing separator",
            PathBuf::from(format!("{}{}", proj.display(), std::path::MAIN_SEPARATOR)),
        ),
        (
            "a \".\" component",
            d.root.join("work").join(".").join("proj"),
        ),
        ("a \"..\" component", proj.join("sub").join("..")),
    ];
    #[cfg(unix)]
    {
        let link = d.root.join("home").join("u").join("link-to-proj");
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&proj, &link).unwrap();
        spellings.push(("a symbolic link", link));
    }
    for (spelling, cwd) in spellings {
        let mut found = ids(&listed(&cwd, &d.storage, &RecordingSink::new()).await);
        found.sort();
        let mut expected = vec![s1, s2];
        expected.sort();
        assert_eq!(found, expected, "{spelling}: {}", cwd.display());
    }
}

#[tokio::test]
async fn ts_0952_a_session_resumed_from_another_directory_is_listed_under_its_recorded_directory() {
    let d = Dirs::new("ts0952");
    let (a, b) = (d.cwd("work/a"), d.cwd("work/b"));
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_t1", "first answer")));
    let t = run_init_id("first", mock_builder(&api, &a, &d.storage).build().unwrap()).await;
    api.push(Response::sse(&text_response("msg_t2", "second answer")));
    let resumed = run_init_id(
        "second",
        mock_builder(&api, &b, &d.storage)
            .resume(t.to_string())
            .build()
            .unwrap(),
    )
    .await;
    assert_eq!(resumed, t);
    assert_eq!(
        ids(&listed(&a, &d.storage, &RecordingSink::new()).await),
        [t]
    );
    assert!(
        listed(&b, &d.storage, &RecordingSink::new())
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn ts_0953_a_file_that_is_no_transcript_is_no_session_and_gets_no_warning() {
    let d = Dirs::new("ts0953");
    let proj = d.cwd("work/proj");
    let s1 = SessionId::new_random();
    one_exchange(&d.storage, &proj, s1, None);
    let s4 = id("44444444-4444-4444-8444-444444444444");
    let s5 = id("55555555-5555-4555-8555-555555555555");
    write_file(
        &d.storage,
        &proj,
        "33333333-3333-4333-8333-333333333333.jsonl",
        b"",
    );
    write_file(
        &d.storage,
        &proj,
        &format!("{s4}.jsonl"),
        &line(&prompt(s4, "P1")),
    );
    let mut cut = line(&session_start(s5, "/work/proj"));
    cut.pop();
    write_file(&d.storage, &proj, &format!("{s5}.jsonl"), &cut);
    write_file(&d.storage, &proj, &format!("{s1}.lock"), b"");
    write_file(&d.storage, &proj, "notes.txt", b"hello");
    let sink = RecordingSink::new();
    assert_eq!(ids(&listed(&proj, &d.storage, &sink).await), [s1]);
    assert!(sink.records().is_empty(), "{:?}", sink.records());
}

#[tokio::test]
async fn ts_0954_values_of_the_entry() {
    let long = format!("fix   the\tbuild\n{}", "x".repeat(4990));
    assert_eq!(long.chars().count(), 5006);
    let control = "say\u{1b}[2Jhi\u{202e}x";
    type Case = (
        &'static str,
        fn(SessionId) -> Vec<serde_json::Value>,
        u64,
        String,
    );
    let cases: Vec<Case> = vec![
        (
            "no exchange",
            |s| {
                vec![
                    record(
                        "system_prompt",
                        s,
                        json!({"text": "SYS", "config_digest": "d"}),
                    ),
                    record(
                        "turn_end",
                        s,
                        json!({"result_uuid": SessionId::new_random().to_string(),
                            "subtype": "success", "cwd": "/work/proj", "model": "m",
                            "permission_mode": "default", "model_usage": {}, "total_cost_usd": 0.0}),
                    ),
                ]
            },
            0,
            String::new(),
        ),
        (
            "records before the first prompt",
            |s| {
                let mut r = vec![user(s, "context", "CTX")];
                r.extend(exchanges(s, 2));
                r
            },
            2,
            "P1".to_owned(),
        ),
        (
            "a prompt of two text blocks and an image",
            |s| {
                vec![
                    message(s, "user", "prompt", json!([text("A"), image(), text("B")])),
                    response(s, "R1"),
                ]
            },
            1,
            "A\nB".to_owned(),
        ),
        (
            "a prompt that holds only an image",
            |s| {
                vec![
                    message(s, "user", "prompt", json!([image()])),
                    response(s, "R1"),
                ]
            },
            1,
            String::new(),
        ),
        (
            "a long prompt with white space runs",
            |s| {
                let long = format!("fix   the\tbuild\n{}", "x".repeat(4990));
                vec![prompt(s, &long), response(s, "R1")]
            },
            1,
            long.clone(),
        ),
        (
            "a prompt with control characters",
            |s| vec![prompt(s, "say\u{1b}[2Jhi\u{202e}x"), response(s, "R1")],
            1,
            control.to_owned(),
        ),
    ];
    for (case, records, turns, first_prompt) in cases {
        let d = Dirs::new("ts0954");
        let proj = d.cwd("work/proj");
        let s1 = SessionId::new_random();
        let at = utc(2026, 12, 3, 9, 30, 0);
        let path = Transcript::new(s1, records(s1))
            .modified(at)
            .write(&d.storage, &proj);
        let entries = listed(&proj, &d.storage, &RecordingSink::new()).await;
        assert_eq!(entries.len(), 1, "{case}");
        let entry = &entries[0];
        assert_eq!(entry.session_id, s1, "{case}");
        assert_eq!(
            path.file_stem().unwrap().to_str().unwrap(),
            s1.to_string(),
            "{case}"
        );
        assert_eq!(entry.modified, at, "{case}");
        assert_eq!(entry.turns, turns, "{case}");
        assert_eq!(entry.first_prompt, first_prompt, "{case}");
    }
}

/// The ERR-DIAG-016 check of C001-TS-0955: S1 and S2 listed, one warning naming S3's file.
async fn left_out_with_err_diag_016(write_s3: impl FnOnce(&Path, &Path, SessionId) -> bool) {
    let d = Dirs::new("ts0955");
    let proj = d.cwd("work/proj");
    let (s1, s2, s3) = (
        SessionId::new_random(),
        SessionId::new_random(),
        SessionId::new_random(),
    );
    one_exchange(&d.storage, &proj, s1, None);
    one_exchange(&d.storage, &proj, s2, None);
    if !write_s3(&d.storage, &proj, s3) {
        return;
    }
    let sink = RecordingSink::new();
    let mut found = ids(&listed(&proj, &d.storage, &sink).await);
    found.sort();
    let mut expected = vec![s1, s2];
    expected.sort();
    assert_eq!(found, expected);
    let records = sink.records();
    assert_eq!(records.len(), 1, "{records:?}");
    let warning = &records[0];
    assert_eq!(warning.level, DiagnosticLevel::Warning);
    assert_eq!(
        warning.code.as_deref(),
        Some("session.transcript_unreadable")
    );
    let rest = warning
        .message
        .strip_prefix("transcript ")
        .unwrap_or_else(|| panic!("{}", warning.message));
    let (path, reason) = rest
        .split_once(" is unreadable, left out of the list: ")
        .unwrap_or_else(|| panic!("{}", warning.message));
    assert!(path.ends_with(&format!("{s3}.jsonl")), "{path}");
    assert!(!reason.is_empty());
}

#[tokio::test]
async fn ts_0955_an_invalid_line_leaves_the_transcript_out_with_err_diag_016() {
    left_out_with_err_diag_016(|storage, cwd, s3| {
        let mut bytes = line(&session_start(
            s3,
            &oxigent_it::session_files::canonical(cwd),
        ));
        bytes.extend(b"not json\n");
        for r in exchanges(s3, 1) {
            bytes.extend(line(&r));
        }
        write_file(storage, cwd, &format!("{s3}.jsonl"), &bytes);
        true
    })
    .await;
}

#[tokio::test]
async fn ts_0955_a_prompt_whose_content_is_a_number_leaves_the_transcript_out_with_err_diag_016() {
    left_out_with_err_diag_016(|storage, cwd, s3| {
        let mut body = exchanges(s3, 1);
        body.push(message(s3, "user", "prompt", json!(5)));
        write_transcript(storage, cwd, s3, &body);
        true
    })
    .await;
}

#[cfg(unix)]
#[tokio::test]
async fn ts_0955_a_transcript_with_mode_0000_is_left_out_with_err_diag_016() {
    left_out_with_err_diag_016(|storage, cwd, s3| {
        let path = write_transcript(storage, cwd, s3, &exchanges(s3, 1));
        mode_0000(&path)
    })
    .await;
}

#[tokio::test]
async fn ts_0956_cut_final_line_and_unknown_kind_are_listed_without_a_warning() {
    for case in ["a cut final prompt", "a record of an unknown kind"] {
        let d = Dirs::new("ts0956");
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
        let sink = RecordingSink::new();
        let entries = listed(&proj, &d.storage, &sink).await;
        assert_eq!(ids(&entries), [s1], "{case}");
        assert_eq!(entries[0].turns, 2, "{case}");
        assert_eq!(entries[0].first_prompt, "P1", "{case}");
        assert!(sink.records().is_empty(), "{case}: {:?}", sink.records());
    }
}

#[tokio::test]
async fn ts_0957_empty_list_when_the_directory_has_no_transcript() {
    let cases = [
        "the storage directory does not exist",
        "only another directory has sessions",
        "the project has no sessions directory",
        "the sessions directory is empty",
        "the sessions directory holds no transcript",
    ];
    for case in cases {
        let d = Dirs::new("ts0957");
        let proj = d.cwd("work/proj");
        match case {
            "only another directory has sessions" => {
                let s4 = SessionId::new_random();
                one_exchange(&d.storage, &d.cwd("work/other"), s4, None);
            }
            "the project has no sessions directory" => {
                let sessions = oxigent_it::session_files::sessions_dir(&d.storage, &proj);
                std::fs::remove_dir(&sessions).unwrap();
            }
            "the sessions directory is empty" => {
                let _ = oxigent_it::session_files::sessions_dir(&d.storage, &proj);
            }
            "the sessions directory holds no transcript" => {
                let name = "33333333-3333-4333-8333-333333333333";
                write_file(&d.storage, &proj, &format!("{name}.jsonl"), b"");
                write_file(&d.storage, &proj, &format!("{name}.lock"), b"");
            }
            _ => {}
        }
        let sink = RecordingSink::new();
        assert!(listed(&proj, &d.storage, &sink).await.is_empty(), "{case}");
        assert!(sink.records().is_empty(), "{case}: {:?}", sink.records());
        if case == "the storage directory does not exist" {
            assert!(
                !d.storage.exists(),
                "{case}: the call created the storage directory"
            );
        }
    }
}

#[cfg(unix)]
#[tokio::test]
async fn ts_0957_empty_list_when_the_sessions_directory_cannot_be_listed() {
    let d = Dirs::new("ts0957u");
    let proj = d.cwd("work/proj");
    let s1 = SessionId::new_random();
    let path = one_exchange(&d.storage, &proj, s1, None);
    if !mode_0000(path.parent().unwrap()) {
        return;
    }
    let sink = RecordingSink::new();
    assert!(listed(&proj, &d.storage, &sink).await.is_empty());
    assert!(sink.records().is_empty(), "{:?}", sink.records());
}

#[test]
fn ts_0954_the_modification_time_helper_sets_whole_seconds() {
    let d = Dirs::new("ts0954m");
    let proj = d.cwd("work/proj");
    let path = write_file(&d.storage, &proj, "x.txt", b"x");
    let at = utc(2026, 12, 3, 9, 30, 0);
    set_modified(&path, at);
    assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), at);
}
