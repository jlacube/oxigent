//! C001-T-094: C001-NFR-009, no panic on malformed input (C001-TC-097; C001-TS-01090,
//! C001-TS-1130).
//!
//! One generator per input kind, each with 10 000 cases set in the code (sweep SW-B-17, since CI
//! sets no `PROPTEST_CASES`): settings files, project-context files, session transcripts, Messages
//! API event streams (bytes through the SSE parser and the assembler, and scripted events through
//! a whole session), model-produced tool inputs through a whole session, Bash command text through
//! the permission analysis, and permission rule strings. Each input ends in a typed error, a
//! skipped-entry warning or an error tool result.
//!
//! A panic hook counts every panic of the test process except the one that the "boom" handler
//! of C001-TS-01090 raises itself (Q-panichook-01); every test ends by checking that the count is
//! 0, so a panic inside a spawned task, which the runtime would turn into an error, still fails.
//! Failing cases are kept in `proptest-regressions/nfr009_props.txt` of this crate and replayed
//! first on every run.
//!
//! The shell-path row of C001-TS-01090 runs on Linux and macOS in a child process (this test
//! binary again, filtered to that row) with `SHELL` removed and a `PATH` that holds no `bash`
//! (sweep SW-B-16), so the environment of the test process stays unchanged; on Windows the
//! `git_bash_path` option names a missing file.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-core/tests/common/mod.rs"]
mod common;
mod support;

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};

use futures_util::StreamExt;
use oxigent::{Message, Options, query};
use oxigent_core::diagnostics::{Diagnostics, Sink};
use oxigent_core::permission::bash::analyse;
use oxigent_core::permission::bash::matcher::{
    all_approved, approved_by_rules, restriction_matches,
};
use oxigent_core::permission::rules::{Layer, parse_rule};
use oxigent_core::prompt::context::{ContextLoader, Sources};
use oxigent_core::session::assemble::Assembler;
use oxigent_core::session::start_query;
use oxigent_core::settings::load::{Content, load_blocking};
use oxigent_core::settings::sources::SourceFile;
use oxigent_core::settings::validate::file_layer;
use oxigent_core::store::restore;
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::seam::RawEvent;
use oxigent_model::sse::SseParser;
use oxigent_protocol::{Diagnostic, DiagnosticLevel, RuleBehavior, SessionId};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use serde_json::{Value, json};

const CHILD: &str = "OXIGENT_NFR009_CHILD";

// ---- panic count (Q-panichook-01) ------------------------------------------------------------

static PANICS: AtomicUsize = AtomicUsize::new(0);
static HOOK: Once = Once::new();

/// Installs the counting hook once; the "boom" handler's own panic is not counted.
fn count_panics() {
    HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let payload = info
                .payload()
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| info.payload().downcast_ref::<String>().cloned())
                .unwrap_or_default();
            if payload != "boom" {
                PANICS.fetch_add(1, Ordering::SeqCst);
            }
            previous(info);
        }));
    });
}

fn assert_no_panic() {
    assert_eq!(
        PANICS.load(Ordering::SeqCst),
        0,
        "panics in the test process"
    );
}

/// 10 000 cases, set in the code (SW-B-17); failing cases are kept in the crate's
/// `proptest-regressions/` folder.
fn config() -> ProptestConfig {
    ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "proptest-regressions/nfr009_props.txt",
        ))),
        ..ProptestConfig::with_cases(10_000)
    }
}

fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap()
    })
}

fn capture() -> (Diagnostics, Arc<Mutex<Vec<Diagnostic>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let sink: Sink = Arc::new(move |d: &Diagnostic| log.lock().unwrap().push(d.clone()));
    (Diagnostics::new(sink, DiagnosticLevel::Warning), seen)
}

/// A directory of this test and thread, created once.
fn scratch(kind: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "oxigent-nfr009-{kind}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

// ---- generators --------------------------------------------------------------------------------

/// Text biased towards JSON structure characters.
fn json_ish() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        3 => "[a-z0-9 ]{0,6}",
        2 => prop::sample::select(vec![
            "{", "}", "[", "]", ":", ",", "\"", "\\", "null", "true", "1e999", "-0", "\\u0000",
            "\\ud800", "\u{feff}", "\n",
        ])
        .prop_map(str::to_owned),
        1 => "\\PC{0,4}",
    ];
    prop::collection::vec(piece, 0..40).prop_map(|p| p.concat())
}

/// A JSON value of any shape, small.
fn any_json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(|n| json!(n)),
        any::<f64>()
            .prop_map(|f| serde_json::Number::from_f64(f).map_or(Value::Null, Value::Number)),
        "\\PC{0,12}".prop_map(Value::String),
    ];
    leaf.prop_recursive(4, 32, 6, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..5).prop_map(Value::Array),
            prop::collection::btree_map("[a-zA-Z_]{0,8}", inner, 0..5)
                .prop_map(|m| Value::Object(m.into_iter().collect())),
        ]
    })
}

/// Bytes of a file: arbitrary bytes, JSON-like text, or a known value with a prefix such as a BOM.
fn file_bytes(known: impl Strategy<Value = Value>) -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![
        prop::collection::vec(any::<u8>(), 0..300),
        json_ish().prop_map(String::into_bytes),
        (
            prop::sample::select(vec![&b""[..], b"\xef\xbb\xbf", b"\xff\xfe", b"\x00"]),
            known
        )
            .prop_map(|(prefix, v)| [prefix, v.to_string().as_bytes()].concat()),
    ]
}

/// A settings value with the keys the runtime reads, holding values of any shape.
fn settings_value() -> impl Strategy<Value = Value> {
    (any_json(), any_json(), any_json(), any_json(), any_json()).prop_map(|(a, b, c, d, e)| {
        json!({"permissions": {"allow": a, "deny": b, "defaultMode": c, "additionalDirectories": d},
               "env": e, "apiKeyHelper": "x", "model": 1})
    })
}

/// One transcript line: a valid record, a valid record cut or with a byte changed, or noise.
fn transcript_line() -> impl Strategy<Value = Vec<u8>> {
    let id = SessionId::new_random();
    let valid = prop_oneof![
        Just(
            json!({"v": 1, "kind": "session_start", "ts": "2026-12-06T10:00:00Z",
                    "session_id": id.to_string(), "cwd": "/proj"})
        ),
        any_json().prop_map(move |content| json!({"v": 1, "kind": "message",
            "ts": "2026-12-06T10:00:00Z", "session_id": id.to_string(),
            "uuid": SessionId::new_random().to_string(), "role": "user", "origin": "prompt",
            "content": content})),
        Just(
            json!({"v": 1, "kind": "message", "ts": "2026-12-06T10:00:00Z",
            "session_id": id.to_string(), "uuid": SessionId::new_random().to_string(),
            "role": "assistant", "origin": "response", "api_message_id": "msg_x",
            "model": "claude-opus-5-5", "usage": {"input_tokens": 1, "output_tokens": 1},
            "content": [{"type": "tool_use", "id": "toolu_1", "name": "Bash", "input": {}}]})
        ),
        any_json().prop_map(move |summary| json!({"v": 1, "kind": "compaction",
            "ts": "2026-12-06T10:00:00Z", "session_id": id.to_string(), "summary": summary})),
        any_json().prop_map(move |v| json!({"v": v, "kind": "turn_end",
            "session_id": id.to_string()})),
    ];
    prop_oneof![
        4 => valid.clone().prop_map(|v| v.to_string().into_bytes()),
        2 => (valid.clone(), any::<prop::sample::Index>())
            .prop_map(|(v, cut)| {
                let line = v.to_string().into_bytes();
                line[..cut.index(line.len() + 1)].to_vec()
            }),
        2 => (valid, any::<prop::sample::Index>(), any::<u8>()).prop_map(|(v, at, byte)| {
            let mut line = v.to_string().into_bytes();
            let i = at.index(line.len());
            line[i] = byte;
            line
        }),
        1 => prop::collection::vec(any::<u8>(), 0..80),
    ]
}

/// One raw Messages API event: a known type with data of any shape, or an unknown type.
fn raw_event() -> impl Strategy<Value = RawEvent> {
    let kind = prop::sample::select(vec![
        "message_start",
        "content_block_start",
        "content_block_delta",
        "content_block_stop",
        "message_delta",
        "message_stop",
        "ping",
        "error",
        "made_up",
    ]);
    let block = prop_oneof![
        Just(json!({"type": "text", "text": ""})),
        Just(json!({"type": "tool_use", "id": "toolu_g", "name": "echo", "input": {}})),
        Just(json!({"type": "thinking", "thinking": "", "signature": ""})),
        any_json(),
    ];
    let delta = prop_oneof![
        "\\PC{0,10}".prop_map(|t| json!({"type": "text_delta", "text": t})),
        json_ish().prop_map(|p| json!({"type": "input_json_delta", "partial_json": p})),
        Just(json!({"type": "signature_delta", "signature": "s"})),
        any_json(),
    ];
    let index = prop_oneof![3 => (0u64..3).prop_map(|i| json!(i)), 1 => any_json()];
    (kind, block, delta, index, any_json()).prop_map(|(kind, block, delta, index, other)| {
        let data = match kind {
            "message_start" => json!({"type": kind, "message": {"id": "msg_g", "type": "message",
                "role": "assistant", "model": "claude-opus-5-5", "content": [],
                "stop_reason": null, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
            "content_block_start" => json!({"type": kind, "index": index, "content_block": block}),
            "content_block_delta" => json!({"type": kind, "index": index, "delta": delta}),
            "content_block_stop" => json!({"type": kind, "index": index}),
            "message_delta" => json!({"type": kind, "delta": {"stop_reason": other},
                "usage": {"output_tokens": 1}}),
            "error" => json!({"type": "error", "error": other}),
            _ => other,
        };
        RawEvent::new(kind, data)
    })
}

/// SSE bytes biased towards the characters that matter to the parser, with whole events mixed in.
fn sse_bytes() -> impl Strategy<Value = Vec<u8>> {
    let piece = prop_oneof![
        3 => prop::collection::vec(any::<u8>(), 0..6),
        2 => prop::sample::select(vec![
            &b"\n"[..], b"\r\n", b"\n\n", b"data: ", b"event: ", b": c\n", b"{", b"}",
        ])
        .prop_map(<[u8]>::to_vec),
        2 => raw_event().prop_map(|e| {
            format!("event: {}\ndata: {}\n\n", e.event, e.data).into_bytes()
        }),
    ];
    prop::collection::vec(piece, 0..20).prop_map(|p| p.concat())
}

/// A model-produced tool input: arbitrary text, JSON-like text or JSON of any shape.
fn tool_input() -> impl Strategy<Value = String> {
    prop_oneof![
        "\\PC{0,40}",
        json_ish(),
        any_json().prop_map(|v| v.to_string()),
        any_json().prop_map(|v| json!({"text": v}).to_string()),
    ]
}

/// Bash command text biased towards the shell's syntax.
fn command_text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        3 => "[a-z]{1,6}",
        3 => prop::sample::select(vec![
            " ", " ", "'", "\"", "\\", "$", "$(", "${", "`", "(", ")", "{", "}", "|", "||", "&",
            "&&", ";", "<", ">", ">>", "2>&1", "<<", "<<'E'\n", "\n", "#", "*", "?", "[", "]",
            "=", "~", "-", "--", "!", "xargs", "sudo", "env", "bash -c", "find", "-exec",
            "/dev/null", "/tmp/x",
        ])
        .prop_map(str::to_owned),
        1 => "\\PC{0,3}",
    ];
    prop::collection::vec(piece, 0..25).prop_map(|p| p.concat())
}

/// A permission rule string: a tool name prefix and specifier-like text.
fn rule_text() -> impl Strategy<Value = String> {
    let tool = prop::sample::select(vec![
        "",
        "Bash",
        "Read",
        "Edit",
        "Write",
        "WebFetch",
        "Glob",
        "mcp__x__y",
        "bash",
        "Bash(",
    ]);
    let piece = prop_oneof![
        2 => "[a-z./~*]{0,5}",
        2 => prop::sample::select(vec![
            "(", ")", ":*", "*", "**", "//", "\\", "domain:", " ", "{", "}", "[", "]", "!", "~/",
        ])
        .prop_map(str::to_owned),
        1 => "\\PC{0,3}",
    ];
    (tool, prop::collection::vec(piece, 0..10)).prop_map(|(t, p)| format!("{t}{}", p.concat()))
}

// ---- runners -----------------------------------------------------------------------------------

/// Runs a session on the mocked model client with the echo tool; returns its messages.
fn session(turns: Vec<Turn>) -> Vec<Message> {
    let mock = MockModelClient::new();
    for turn in turns {
        mock.push(turn);
    }
    let echo = common::Echo::new("echo");
    runtime().block_on(async {
        common::collect(start_query(
            common::spec_with(&[echo]),
            Arc::new(mock),
            common::prompt("go"),
        ))
        .await
    })
}

/// A `tool_use` response whose calls stream their raw input text in two deltas, cut at a char
/// boundary (the shared `common::response` cuts at a byte offset, which is meant for ASCII text).
fn raw_calls(calls: &[(String, &str, String)]) -> Turn {
    let mut turn = Turn::stream().event(RawEvent::new(
        "message_start",
        json!({"type": "message_start", "message": {"id": "msg_1", "type": "message",
            "role": "assistant", "model": "claude-opus-5-5", "content": [],
            "stop_reason": null, "usage": {"input_tokens": 10, "output_tokens": 1}}}),
    ));
    for (index, (id, name, raw)) in calls.iter().enumerate() {
        let mut cut = raw.len() / 2;
        while !raw.is_char_boundary(cut) {
            cut -= 1;
        }
        let (a, b) = raw.split_at(cut);
        let delta = |part: &str| {
            RawEvent::new(
                "content_block_delta",
                json!({"type": "content_block_delta", "index": index,
                       "delta": {"type": "input_json_delta", "partial_json": part}}),
            )
        };
        turn = turn
            .event(RawEvent::new(
                "content_block_start",
                json!({"type": "content_block_start", "index": index, "content_block":
                    {"type": "tool_use", "id": id, "name": name, "input": {}}}),
            ))
            .event(delta(a))
            .event(delta(b))
            .event(RawEvent::new(
                "content_block_stop",
                json!({"type": "content_block_stop", "index": index}),
            ));
    }
    turn.event(RawEvent::new(
        "message_delta",
        json!({"type": "message_delta", "delta": {"stop_reason": "tool_use"},
               "usage": {"output_tokens": 7}}),
    ))
    .event(RawEvent::new(
        "message_stop",
        json!({"type": "message_stop"}),
    ))
}

fn ends_with_result(messages: &[Message]) -> bool {
    matches!(messages.last(), Some(Message::Result(_)))
}

proptest! {
    #![proptest_config(config())]

    /// Settings files: a typed layer or one skipped-file warning (C001-REQ-0146).
    #[test]
    fn nfr009_settings_files(bytes in file_bytes(settings_value())) {
        count_panics();
        let path = scratch("settings").join("settings.json");
        std::fs::write(&path, &bytes).unwrap();
        let loaded = load_blocking(&[SourceFile { layer: Layer::UserSettings, path }]);
        let (diagnostics, seen) = capture();
        let _ = file_layer(&loaded[0], &diagnostics);
        if matches!(loaded[0].content, Content::Invalid(_)) {
            prop_assert!(!seen.lock().unwrap().is_empty(), "no warning for an invalid file");
        }
        assert_no_panic();
    }

    /// Project-context files: a bad file is skipped with a warning naming it, and the others
    /// still load (C001-REQ-1112, C001-TS-1130).
    #[test]
    fn nfr009_project_context_files(bytes in file_bytes("\\PC{0,40}".prop_map(Value::String))) {
        count_panics();
        let home = scratch("context");
        let app = home.join("repo").join("app");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(home.join("repo").join("CLAUDE.md"), "R-RULE").unwrap();
        let bad = app.join("CLAUDE.md");
        std::fs::write(&bad, &bytes).unwrap();
        let (diagnostics, seen) = capture();
        let sources = Sources { user: false, project: true, local: false };
        let text = ContextLoader::new(&app, Some(&home), Some(&home.join(".oxigent")), sources, diagnostics)
            .at_start()
            .unwrap_or_default();
        prop_assert!(text.contains("R-RULE"), "the good file is lost");
        if std::str::from_utf8(&bytes).is_err() {
            let named = seen.lock().unwrap().iter().any(|d| {
                d.code.as_deref() == Some("context.file_unreadable")
                    && d.message.contains(&bad.display().to_string())
            });
            prop_assert!(named, "no warning naming the bad file");
        }
        assert_no_panic();
    }

    /// Session transcripts: a restored history or a typed error.
    #[test]
    fn nfr009_session_transcripts(lines in prop::collection::vec(transcript_line(), 0..12),
                                  newline_at_end in any::<bool>()) {
        count_panics();
        let mut bytes = lines.join(&b'\n');
        if newline_at_end {
            bytes.push(b'\n');
        }
        let _ = restore::parse(&bytes);
        assert_no_panic();
    }

    /// Event-stream bytes through the SSE parser, the event decoder and the assembler.
    #[test]
    fn nfr009_event_stream_bytes(bytes in sse_bytes(), cut in any::<prop::sample::Index>()) {
        count_panics();
        let mut parser = SseParser::new();
        let cut = cut.index(bytes.len() + 1);
        let mut events = parser.push(&bytes[..cut]);
        events.extend(parser.push(&bytes[cut..]));
        parser.finish();
        let mut assembler = Assembler::new(SessionId::new_random());
        for event in events {
            if let Ok(raw) = event.into_raw() {
                let _ = assembler.push(&raw);
            }
        }
        assert_no_panic();
    }

    /// Scripted event streams through a whole session: it ends with a result message.
    #[test]
    fn nfr009_event_streams_in_a_session(events in prop::collection::vec(raw_event(), 0..10)) {
        count_panics();
        let turn = events.into_iter().fold(Turn::stream(), Turn::event);
        let messages = session(vec![turn, Turn::text("claude-opus-5-5", "done")]);
        prop_assert!(ends_with_result(&messages), "{:?}", messages.last());
        assert_no_panic();
    }

    /// Model-produced tool inputs through a whole session: each call gets a result, an error
    /// result for an invalid input, and the session ends with a result message.
    #[test]
    fn nfr009_tool_inputs_in_a_session(inputs in prop::collection::vec(tool_input(), 1..4),
                                       unknown in any::<bool>()) {
        count_panics();
        let calls: Vec<(String, &str, String)> = inputs
            .into_iter()
            .enumerate()
            .map(|(i, raw)| {
                let name = if unknown && i == 0 { "nope" } else { "echo" };
                (format!("toolu_{i}"), name, raw)
            })
            .collect();
        let messages = session(vec![
            raw_calls(&calls),
            common::response("msg_2", &[common::text("done")], "end_turn"),
        ]);
        prop_assert!(ends_with_result(&messages), "{:?}", messages.last());
        assert_no_panic();
    }

    /// Bash command text through the permission analysis and the rule matcher.
    #[test]
    fn nfr009_bash_command_text(command in command_text(), spec in command_text()) {
        count_panics();
        let analysis = analyse(&command);
        let specs = [Some(spec.as_str()), None];
        let _ = restriction_matches(&analysis, &command, &specs);
        let _ = all_approved(&analysis, |sub| approved_by_rules(sub, &specs));
        assert_no_panic();
    }

    /// Permission rule strings: a rule or a typed parse error.
    #[test]
    fn nfr009_permission_rule_strings(text in rule_text(), deny in any::<bool>()) {
        count_panics();
        let behavior = if deny { RuleBehavior::Deny } else { RuleBehavior::Allow };
        let _ = parse_rule(behavior, &text);
        let _ = oxigent::PermissionRule::new(&text, None);
        assert_no_panic();
    }
}

// ---- C001-TS-01090 -----------------------------------------------------------------------------

#[test]
fn ts_01090_a_tool_call_whose_input_is_not_json() {
    count_panics();
    let messages = session(vec![
        common::response(
            "msg_1",
            &[common::call_raw("t1", "echo", "not json".to_owned())],
            "tool_use",
        ),
        common::response("msg_2", &[common::text("done")], "end_turn"),
    ]);
    assert!(ends_with_result(&messages), "{:?}", messages.last());
    assert_no_panic();
}

#[test]
fn ts_01090_a_stream_cut_after_message_start() {
    count_panics();
    let cut = || {
        Turn::stream().event(RawEvent::new(
            "message_start",
            json!({"type": "message_start", "message": {"id": "msg_c", "type": "message",
                "role": "assistant", "model": "claude-opus-5-5", "content": [],
                "stop_reason": null, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
        ))
    };
    let messages = session(vec![cut(), cut(), cut(), cut(), cut()]);
    assert!(ends_with_result(&messages), "{:?}", messages.last());
    assert_no_panic();
}

#[test]
fn ts_01090_max_turns_0_is_a_typed_configuration_error_at_build() {
    count_panics();
    let error = Options::builder()
        .persist_session(false)
        .cwd(std::env::temp_dir())
        .max_turns(0)
        .build()
        .expect_err("rejected at build");
    assert_eq!(error.code(), "ERR-CFG-001");
    assert!(error.to_string().contains("max_turns"), "{error}");
    assert_no_panic();
}

#[test]
fn ts_01090_a_boom_custom_tool_handler_panics() {
    count_panics();
    let boom = common::Fixture::with(
        "boom",
        false,
        json!({"type": "object"}),
        common::Behavior::Panic("boom"),
    );
    let mock = MockModelClient::new();
    mock.push(common::response(
        "msg_1",
        &[common::call("t1", "boom", json!({}))],
        "tool_use",
    ));
    mock.push(common::response(
        "msg_2",
        &[common::text("done")],
        "end_turn",
    ));
    let messages = runtime().block_on(async {
        common::collect(start_query(
            common::spec_fixtures(&[boom]),
            Arc::new(mock),
            common::prompt("go"),
        ))
        .await
    });
    assert!(ends_with_result(&messages), "{:?}", messages.last());
    assert_no_panic();
}

/// One facade query against the mock Messages API: a call of `tool` with `input`, then a text
/// answer. Returns the messages and the body of the second request.
async fn facade_call(
    tool: &str,
    input: Value,
    options: impl FnOnce(oxigent::OptionsBuilder) -> oxigent::OptionsBuilder,
) -> (Vec<Message>, Value) {
    let cwd = scratch("facade");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&support::tool_call(
        "msg_1", "toolu_1", tool, &input,
    )));
    api.push(Response::sse(&support::text_response("msg_2", "done")));
    let builder = support::scrubbed("nfr009")
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .cwd(&cwd)
        .persist_session(false)
        .allowed_tools([tool]);
    let mut stream = query("go".to_owned(), options(builder).build().unwrap());
    let mut messages = Vec::new();
    while let Some(item) = stream.next().await {
        messages.push(item.unwrap());
    }
    let second = api
        .requests()
        .get(1)
        .map(|r| r.body.clone())
        .unwrap_or_default();
    (messages, second)
}

/// The tool result of `toolu_1` in a request body.
fn tool_result(body: &Value) -> Value {
    body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["content"].as_array().into_iter().flatten())
        .find(|b| b["type"] == "tool_result" && b["tool_use_id"] == "toolu_1")
        .cloned()
        .unwrap_or_else(|| panic!("no tool result: {body}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn ts_01090_the_model_calls_read_on_a_file_that_does_not_exist() {
    count_panics();
    let missing = scratch("read").join("missing.txt");
    let (messages, second) = facade_call(
        "Read",
        json!({"file_path": missing.display().to_string()}),
        |b| b,
    )
    .await;
    assert!(ends_with_result(&messages), "{:?}", messages.last());
    assert_eq!(tool_result(&second)["is_error"], true);
    assert_no_panic();
}

/// The shell-path row; on Linux and macOS the child half (SW-B-16).
async fn shell_path_row(options: impl FnOnce(oxigent::OptionsBuilder) -> oxigent::OptionsBuilder) {
    count_panics();
    let (messages, second) = facade_call("Bash", json!({"command": "echo hi"}), options).await;
    assert!(ends_with_result(&messages), "{:?}", messages.last());
    let result = tool_result(&second);
    assert_eq!(result["is_error"], true, "{result}");
    assert!(
        result.to_string().to_lowercase().contains("shell"),
        "not the shell-not-found result: {result}"
    );
    assert_no_panic();
    println!("\nSHELL ROW DONE");
}

#[tokio::test(flavor = "multi_thread")]
async fn ts_01090_the_model_calls_bash_with_the_shell_path_pointing_to_a_missing_file() {
    if std::env::var_os(CHILD).is_some() {
        shell_path_row(|b| b).await;
        return;
    }
    if cfg!(windows) {
        let missing = scratch("shell").join("no-git").join("bin").join("bash.exe");
        shell_path_row(move |b| b.git_bash_path(missing)).await;
        return;
    }
    // A PATH that holds no bash, and no SHELL: the Bash call meets no shell.
    let empty = scratch("shell-path");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "ts_01090_the_model_calls_bash_with_the_shell_path_pointing_to_a_missing_file",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD, "1")
        .env_remove("SHELL")
        .env("PATH", &empty)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("SHELL ROW DONE"),
        "child: {}\n{stdout}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(std::env::var_os("PATH").is_some_and(|p| p != empty.as_os_str()));
}
