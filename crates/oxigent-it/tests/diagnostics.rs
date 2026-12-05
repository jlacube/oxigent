//! Extension of C001-TC-016 (C001-T-117): diagnostics of a query over HTTP. It covers records with
//! severity, message and session ID, no secret in any record, nothing written anywhere without a
//! route, a developer route to standard error, and tracing forwarding (C001-REQ-0151,
//! C001-REQ-0152). C001-TS-01097 to C001-TS-01100, C001-TS-01103.
//!
//! C001-TS-01099 and C001-TS-01100 run `query()` in a child test process: this test binary run
//! again with `OXIGENT_DIAG_CHILD` naming the case. The child prints a marker line before and after
//! the query so the parent can tell its own standard output apart from the test harness's.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::process::Command;
use std::sync::{Arc, Mutex};

use oxigent::{Diagnostic, DiagnosticLevel, Message, SystemMessage};
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_it::recording_proxy::RecordingProxy;
use oxigent_it::sink::RecordingSink;
use support::{against, run, text_response, text_response_from};

const UNPRICED: &str = "gateway-model-x";
const CHILD: &str = "OXIGENT_DIAG_CHILD";
const BEGIN: &str = "<<oxigent-diag-begin>>";
const END: &str = "<<oxigent-diag-end>>";

fn ok() -> Response {
    Response::sse(&text_response("msg_1", "Ok"))
}

/// A successful response reported by the unpriced model.
fn unpriced_ok() -> Response {
    Response::sse(&text_response_from("msg_1", "Ok", UNPRICED))
}

fn init_session(messages: &[Message]) -> oxigent::SessionId {
    match messages.first() {
        Some(Message::System(SystemMessage::Init(init))) => init.session_id,
        other => panic!("init first: {other:?}"),
    }
}

#[tokio::test]
async fn ts_01097_a_warning_arrives_as_a_diagnostic_record() {
    let api = MockApi::start().await.unwrap();
    api.push(unpriced_ok());
    let sink = RecordingSink::new();
    let options = against(&api.base_url(), "01097")
        .model(UNPRICED)
        .diagnostics(sink.clone())
        .diagnostics_level(DiagnosticLevel::Debug)
        .build()
        .unwrap();
    let messages = run("Hi", options).await;
    let session = init_session(&messages);
    let warnings = sink.at(DiagnosticLevel::Warning);
    assert!(
        warnings
            .iter()
            .any(|d| d.message.contains(UNPRICED) && d.session_id == Some(session)),
        "{warnings:?}"
    );
    let debug = sink.at(DiagnosticLevel::Debug);
    assert!(
        debug.iter().any(|d| d.session_id == Some(session)),
        "{debug:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn ts_01098_diagnostic_records_hold_no_secret() {
    let canary = "sk-canary-7f3a9c2e51";
    let api = MockApi::start().await.unwrap();
    api.push(Response::error(529, "overloaded_error", "busy"));
    api.push(ok());
    let sink = RecordingSink::new();
    let options = support::scrubbed("01098")
        .api_key(canary)
        .base_url(api.base_url())
        .diagnostics(sink.clone())
        .diagnostics_level(DiagnosticLevel::Debug)
        .build()
        .unwrap();
    let messages = support::virtual_time(run("Hi", options)).await;
    assert_eq!(api.requests().len(), 2, "a retried request");
    assert!(matches!(messages.last(), Some(Message::Result(r)) if !r.is_error));
    let records = sink.records();
    assert!(!records.is_empty());
    for record in &records {
        let shown = format!("{record:?}");
        for start in 0..=canary.len() - 8 {
            let part = &canary[start..start + 8];
            assert!(!shown.contains(part), "{part:?} in {shown}");
        }
    }
}

/// Runs this test binary again for `case`; returns its standard output between the markers and
/// its whole standard error.
fn child(case: &str, test: &str, envs: &[(&str, String)]) -> (String, String) {
    let exe = std::env::current_exe().unwrap();
    let mut command = Command::new(exe);
    command
        .args([test, "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD, case);
    for (name, value) in envs {
        command.env(name, value);
    }
    let output = command.output().expect("child test process");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "child failed:\n{stdout}\n{stderr}");
    let begin = stdout.find(BEGIN).expect("begin marker") + BEGIN.len();
    let end = stdout.find(END).expect("end marker");
    (stdout[begin..end].trim().to_owned(), stderr)
}

/// The child side: one query with an unpriced model and the diagnostics of `case`.
async fn child_query(case: &str) {
    let api = MockApi::start().await.unwrap();
    api.push(unpriced_ok());
    let mut builder = against(&api.base_url(), "diag-child").model(UNPRICED);
    builder = match case {
        // Session persistence off: no transcript outside the working directory (D-018).
        "unrouted" => builder
            .diagnostics_level(DiagnosticLevel::Debug)
            .persist_session(false),
        "stderr" => builder
            .diagnostics(|d: &Diagnostic| eprintln!("oxigent {:?}: {}", d.level, d.message))
            .diagnostics_level(DiagnosticLevel::Warning),
        other => panic!("unknown case {other}"),
    };
    let options = builder.build().unwrap();
    println!("{BEGIN}");
    let messages = run("Hi", options).await;
    println!("{END}");
    assert!(matches!(messages.last(), Some(Message::Result(_))));
}

fn files_under(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                found.extend(files_under(&path));
            } else {
                found.push(path);
            }
        }
    }
    found
}

#[tokio::test]
async fn ts_01099_enabled_but_unrouted_diagnostics_stay_in_the_process() {
    if let Ok(case) = std::env::var(CHILD) {
        if case == "unrouted" {
            child_query(&case).await;
        }
        return;
    }
    // The child's temporary and home directories are fresh, and every connection to a host other
    // than 127.0.0.1 goes through a refusing recording proxy.
    let scratch = support::temp_dir("01099-scratch");
    let proxy = RecordingProxy::start().unwrap();
    let envs = [
        ("TMP", scratch.display().to_string()),
        ("TEMP", scratch.display().to_string()),
        ("TMPDIR", scratch.display().to_string()),
        ("HOME", scratch.display().to_string()),
        ("USERPROFILE", scratch.display().to_string()),
        ("HTTPS_PROXY", proxy.url()),
        ("HTTP_PROXY", proxy.url()),
        // The local mock server is reached directly (the env option does not reach the proxy
        // rules, C001-IF-001 §11).
        ("NO_PROXY", "127.0.0.1".to_owned()),
    ];
    let (stdout, stderr) = child(
        "unrouted",
        "ts_01099_enabled_but_unrouted_diagnostics_stay_in_the_process",
        &envs,
    );
    assert!(stdout.is_empty(), "standard output: {stdout}");
    assert!(stderr.trim().is_empty(), "standard error: {stderr}");
    let created: Vec<_> = files_under(&scratch)
        .into_iter()
        // The child's own working directory for the query lives under the scratch temp dir.
        .filter(|p| !p.to_string_lossy().contains("diag-child"))
        .collect();
    assert!(created.is_empty(), "files created: {created:?}");
    assert!(
        proxy.requests().is_empty(),
        "connections: {:?}",
        proxy.requests()
    );
}

#[tokio::test]
async fn ts_01100_diagnostics_routed_to_standard_error_appear_there() {
    if let Ok(case) = std::env::var(CHILD) {
        if case == "stderr" {
            child_query(&case).await;
        }
        return;
    }
    let (_, stderr) = child(
        "stderr",
        "ts_01100_diagnostics_routed_to_standard_error_appear_there",
        &[],
    );
    assert!(
        stderr.contains("Warning") && stderr.contains(UNPRICED),
        "standard error: {stderr}"
    );
}

// --- C001-TS-01103: a minimal recording tracing subscriber -------------------------------------

/// One recorded tracing event: level, target and its fields as text.
#[derive(Debug, Clone)]
struct Event {
    level: tracing::Level,
    target: String,
    fields: Vec<(String, String)>,
}

#[derive(Default)]
struct Recorder {
    events: Arc<Mutex<Vec<Event>>>,
}

struct Fields<'a>(&'a mut Vec<(String, String)>);

impl tracing::field::Visit for Fields<'_> {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        self.0.push((field.name().to_owned(), format!("{value:?}")));
    }

    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        self.0.push((field.name().to_owned(), value.to_owned()));
    }
}

impl tracing::Subscriber for Recorder {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut fields = Vec::new();
        event.record(&mut Fields(&mut fields));
        self.events.lock().unwrap().push(Event {
            level: *event.metadata().level(),
            target: event.metadata().target().to_owned(),
            fields,
        });
    }

    fn enter(&self, _: &tracing::span::Id) {}

    fn exit(&self, _: &tracing::span::Id) {}
}

#[tokio::test(flavor = "current_thread")]
async fn ts_01103_diagnostics_forwarded_to_tracing_arrive_as_tracing_events() {
    let recorder = Recorder::default();
    let events = Arc::clone(&recorder.events);
    // The session task runs on this thread (current-thread runtime), under this default.
    let _guard = tracing::subscriber::set_default(recorder);
    let api = MockApi::start().await.unwrap();
    api.push(unpriced_ok());
    let options = against(&api.base_url(), "01103")
        .model(UNPRICED)
        .diagnostics(oxigent::TracingSink)
        .diagnostics_level(DiagnosticLevel::Warning)
        .build()
        .unwrap();
    let messages = run("Hi", options).await;
    let session = init_session(&messages).to_string();
    let events = events.lock().unwrap().clone();
    let found = events.iter().any(|e| {
        e.level == tracing::Level::WARN
            && e.target == "oxigent"
            && e.fields.iter().any(|(_, v)| v.contains(UNPRICED))
            && e.fields
                .iter()
                .any(|(k, v)| k == "session_id" && v.contains(&session))
    });
    assert!(found, "{events:?}");
}
