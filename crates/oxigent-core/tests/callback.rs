//! C001-T-045: the permission callback at the ask outcome (C001-REQ-0748 to C001-REQ-0756,
//! C001-REQ-0767, C001-REQ-0768). Scenarios C001-TS-0763, C001-TS-0766 to C001-TS-0771,
//! C001-TS-0789, C001-TS-0793, C001-TS-03012 and C001-TS-03013, with stub tools under the
//! built-in names (`60-test-plan.md` §8 rule 3) and a recording callback at the engine's seam: the
//! recording permission handler of `oxigent-it` drives the public trait, which `oxigent-core`
//! tests cannot depend on, and its C001-TC-019 self-test runs against that trait in
//! `oxigent-it`. C001-T-046 adds C001-TS-0764, C001-TS-0788 and C001-TS-0794 to this file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{
    Behavior, Echo, Fixture, call, collect, prompt, response, result_of, result_text,
    results_of_request, spec_fixtures, spec_with, text,
};
use futures_util::StreamExt;
use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, Outcome, PermissionEngine};
use oxigent_core::permission::gate::{
    AskReason, CallbackDecision, CallbackRequest, GateCallback, GateDecision, GateRequest,
};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::path::{lexical, slash_text};
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::session::{SessionSpec, start_client, start_query, start_query_with};
use oxigent_model::mock::MockModelClient;
use oxigent_protocol::{
    Message, MessageId, PermissionMode, PermissionUpdateKind, RuleBehavior, SessionId,
    SystemMessage, TerminalReason, ToolResultContent,
};
use serde_json::{Value, json};
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;

fn project(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "oxigent-callback-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::canonicalize(&root).unwrap()
}

type Answers = Arc<Mutex<Vec<Result<CallbackDecision, String>>>>;

/// A callback that records each request and answers from a script (the last answer repeats).
#[derive(Clone, Default)]
struct Recording {
    requests: Arc<Mutex<Vec<CallbackRequest>>>,
    answers: Answers,
}

impl Recording {
    fn answering(answer: Result<CallbackDecision, String>) -> Self {
        let recording = Self::default();
        recording.answers.lock().unwrap().push(answer);
        recording
    }

    fn callback(&self) -> GateCallback {
        let this = self.clone();
        Arc::new(move |request: CallbackRequest| {
            this.requests.lock().unwrap().push(request);
            let answer = {
                let mut answers = this.answers.lock().unwrap();
                if answers.len() > 1 {
                    answers.remove(0)
                } else {
                    answers[0].clone()
                }
            };
            Box::pin(async move { answer })
        })
    }

    fn requests(&self) -> Vec<CallbackRequest> {
        self.requests.lock().unwrap().clone()
    }
}

fn allow() -> Result<CallbackDecision, String> {
    Ok(CallbackDecision::Allow {
        updated_input: None,
        updates: Vec::new(),
    })
}

fn allow_with(input: Value) -> Result<CallbackDecision, String> {
    Ok(CallbackDecision::Allow {
        updated_input: Some(input),
        updates: Vec::new(),
    })
}

fn engine_with(
    cwd: &Path,
    rules: &[(RuleBehavior, &str)],
    mode: PermissionMode,
    blocks: OutsideBlocks,
    callback: Option<GateCallback>,
) -> PermissionEngine {
    let mut set = RuleSet::new();
    for (behavior, text) in rules {
        set.add_text(Layer::Options, *behavior, text, &Diagnostics::disabled())
            .unwrap();
    }
    PermissionEngine::new(EngineConfig {
        rules: set,
        dirs: WorkingDirs::new(DirForms::of(cwd, cwd)),
        blocks,
        mode: Arc::new(ModeState::new(mode, true)),
        cwd: cwd.to_path_buf(),
        home: None,
        shell_home: None,
        callback,
        diagnostics: Diagnostics::disabled(),
    })
}

fn engine(cwd: &Path, callback: &Recording) -> PermissionEngine {
    engine_with(
        cwd,
        &[],
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(callback.callback()),
    )
}

fn with_gate(mut spec: SessionSpec, gate: PermissionEngine) -> SessionSpec {
    spec.gate = Arc::new(gate);
    spec
}

/// The Bash stand-in with the real tool's input schema: `command` only.
fn strict_bash() -> Fixture {
    Fixture::with(
        "Bash",
        false,
        json!({"type": "object", "required": ["command"], "additionalProperties": false,
               "properties": {"command": {"type": "string"}}}),
        Behavior::Content(vec![ToolResultContent::Text { text: "ran".into() }], false),
    )
}

/// A mock that requests `calls` and then answers with text.
fn mock_calling(calls: &[Value]) -> Arc<MockModelClient> {
    let mock = MockModelClient::new();
    mock.push(response("msg_1", calls, "tool_use"));
    mock.push(response("msg_2", &[text("done")], "end_turn"));
    Arc::new(mock)
}

#[tokio::test]
async fn callback_arguments_ts_0763() {
    let p = project("ts0763");
    let outside = std::env::temp_dir().join("oxigent-elsewhere").join("hosts");
    let input = json!({"file_path": outside.to_string_lossy()});
    let recording = Recording::answering(allow());
    let write = Echo::new("Write");
    let mock = mock_calling(&[call("toolu_01", "Write", input.clone())]);
    collect(start_query(
        with_gate(
            spec_with(std::slice::from_ref(&write)),
            engine(&p, &recording),
        ),
        mock,
        prompt("Go"),
    ))
    .await;
    let asked = recording.requests();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].call.tool_name, "Write");
    assert_eq!(asked[0].call.input, input);
    assert_eq!(asked[0].call.tool_use_id, "toolu_01");
    assert!(matches!(
        asked[0].context.reason,
        AskReason::OutsideWorkingDirectories { .. }
    ));
    assert_eq!(
        asked[0].context.blocked_path.as_deref(),
        Some(outside.as_path())
    );

    let recording = Recording::answering(allow());
    let bash = Echo::new("Bash");
    let gate = engine_with(
        &p,
        &[],
        PermissionMode::AcceptEdits,
        OutsideBlocks::default(),
        Some(recording.callback()),
    );
    let mock = mock_calling(&[call("toolu_01", "Bash", json!({"command": "make release"}))]);
    collect(start_query(
        with_gate(spec_with(std::slice::from_ref(&bash)), gate),
        mock,
        prompt("Go"),
    ))
    .await;
    let asked = recording.requests();
    assert_eq!(asked[0].call.tool_name, "Bash");
    assert_eq!(asked[0].context.reason, AskReason::NoMatchingRule);
    assert_eq!(asked[0].context.blocked_path, None, "no blocked path");
    assert_eq!(bash.calls(), 1, "allowed: run (C001-REQ-0750)");
}

#[tokio::test]
async fn callback_invalid_changed_input_ts_0766() {
    let p = project("ts0766");
    let recording = Recording::answering(allow_with(json!({"cmd": "make test"})));
    let bash = strict_bash();
    let mock = mock_calling(&[call("t1", "Bash", json!({"command": "make test"}))]);
    collect(start_query(
        with_gate(
            spec_fixtures(std::slice::from_ref(&bash)),
            engine(&p, &recording),
        ),
        mock.clone(),
        prompt("Go"),
    ))
    .await;
    assert_eq!(bash.run_count(), 0, "the Bash tool does not run");
    let result = &results_of_request(&mock, 1)[0];
    assert_eq!(result["is_error"], true);
    assert!(result_text(result).contains("Invalid input"), "{result}");
}

#[tokio::test]
async fn callback_deny_message_reaches_model_and_application_ts_0767() {
    let p = project("ts0767");
    let recording = Recording::answering(Ok(CallbackDecision::Deny {
        message: "not on Fridays".into(),
        interrupt: false,
    }));
    let bash = Echo::new("Bash");
    let mock = mock_calling(&[call("t1", "Bash", json!({"command": "make release"}))]);
    let messages = collect(start_query(
        with_gate(
            spec_with(std::slice::from_ref(&bash)),
            engine(&p, &recording),
        ),
        mock.clone(),
        prompt("Go"),
    ))
    .await;
    assert!(result_text(&results_of_request(&mock, 1)[0]).contains("not on Fridays"));
    let reason = messages.iter().find_map(|m| match m {
        Message::System(SystemMessage::PermissionDenied(d)) => Some(d.reason.clone()),
        _ => None,
    });
    assert_eq!(reason.as_deref(), Some("not on Fridays"));
    assert_eq!(bash.calls(), 0);
}

#[tokio::test]
async fn callback_interrupting_deny_ts_0768() {
    let p = project("ts0768");
    let recording = Recording::answering(Ok(CallbackDecision::Deny {
        message: "stop".into(),
        interrupt: true,
    }));
    let bash = Echo::new("Bash");
    let mock = mock_calling(&[call("t1", "Bash", json!({"command": "make release"}))]);
    let messages = collect(start_query(
        with_gate(
            spec_with(std::slice::from_ref(&bash)),
            engine(&p, &recording),
        ),
        mock.clone(),
        prompt("Go"),
    ))
    .await;
    assert_eq!(mock.requests().len(), 1, "no further request in that turn");
    // The outcome of an application interrupt while tools run (C001-T-030).
    assert_eq!(
        result_of(&messages).terminal_reason,
        Some(TerminalReason::AbortedTools)
    );
}

#[tokio::test(start_paused = true)]
async fn callback_a_slow_answer_still_counts_ts_0769() {
    let p = project("ts0769");
    let bash = Echo::new("Bash");
    let callback: GateCallback = Arc::new(|_| {
        Box::pin(async {
            tokio::time::sleep(Duration::from_secs(2 * 3600)).await;
            Ok(CallbackDecision::Allow {
                updated_input: None,
                updates: Vec::new(),
            })
        })
    });
    let gate = engine_with(
        &p,
        &[],
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(callback),
    );
    let mock = mock_calling(&[call("t1", "Bash", json!({"command": "make release"}))]);
    let messages = collect(start_query(
        with_gate(spec_with(std::slice::from_ref(&bash)), gate),
        mock,
        prompt("Go"),
    ))
    .await;
    assert_eq!(bash.calls(), 1, "make release runs after the answer");
    assert_eq!(
        result_of(&messages).terminal_reason,
        Some(TerminalReason::Completed),
        "no timeout"
    );
}

/// A callback that signals when asked and answers allow only once released.
fn waiting() -> (GateCallback, Arc<Notify>, Arc<Notify>) {
    let (asked, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let (a, r) = (Arc::clone(&asked), Arc::clone(&release));
    let callback: GateCallback = Arc::new(move |_| {
        let (a, r) = (Arc::clone(&a), Arc::clone(&r));
        Box::pin(async move {
            a.notify_one();
            r.notified().await;
            Ok(CallbackDecision::Allow {
                updated_input: None,
                updates: Vec::new(),
            })
        })
    });
    (callback, asked, release)
}

#[tokio::test]
async fn callback_abandoned_on_interrupt_ts_0770() {
    let p = project("ts0770i");
    let target = p.join("a.txt");
    let write = Echo::new("Write");
    let (callback, asked, release) = waiting();
    let gate = engine_with(
        &p,
        &[],
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(callback),
    );
    let mock = mock_calling(&[call(
        "t1",
        "Write",
        json!({"file_path": target.to_string_lossy()}),
    )]);
    let (handle, mut stream) = start_client(
        with_gate(spec_with(std::slice::from_ref(&write)), gate),
        mock,
    );
    handle.send("write it").await.unwrap();
    asked.notified().await;
    handle.interrupt().await.unwrap();
    release.notify_one();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(
        write.calls(),
        0,
        "an allow answered afterwards runs nothing"
    );
    assert!(!target.exists());
    handle.close().await;
    while stream.next().await.is_some() {}
}

#[tokio::test]
async fn callback_abandoned_on_cancel_ts_0770() {
    let p = project("ts0770c");
    let target = p.join("a.txt");
    let write = Echo::new("Write");
    let (callback, asked, release) = waiting();
    let gate = engine_with(
        &p,
        &[],
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(callback),
    );
    let mock = mock_calling(&[call(
        "t1",
        "Write",
        json!({"file_path": target.to_string_lossy()}),
    )]);
    let cancel = CancellationToken::new();
    let stream = start_query_with(
        with_gate(spec_with(std::slice::from_ref(&write)), gate),
        mock,
        prompt("Go"),
        MessageId::new_random(),
        cancel.clone(),
    );
    let drain = tokio::spawn(collect(stream));
    asked.notified().await;
    cancel.cancel();
    release.notify_one();
    drain.await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(write.calls(), 0);
    assert!(!target.exists());
}

#[tokio::test]
async fn callback_error_or_panic_denies_ts_0771() {
    let p = project("ts0771");
    let failing: [(GateCallback, &str); 2] = [
        (
            Arc::new(|_| Box::pin(async { Err("db down".to_owned()) })),
            "db down",
        ),
        (Arc::new(|_| Box::pin(async { panic!("boom") })), "boom"),
    ];
    for (callback, expected) in failing {
        let bash = Echo::new("Bash");
        let gate = engine_with(
            &p,
            &[],
            PermissionMode::Default,
            OutsideBlocks::default(),
            Some(callback),
        );
        let mock = mock_calling(&[call("t1", "Bash", json!({"command": "make release"}))]);
        let messages = collect(start_query(
            with_gate(spec_with(std::slice::from_ref(&bash)), gate),
            mock.clone(),
            prompt("Go"),
        ))
        .await;
        assert_eq!(bash.calls(), 0, "{expected}");
        assert!(
            result_text(&results_of_request(&mock, 1)[0]).contains(expected),
            "{expected}"
        );
        assert_eq!(
            result_of(&messages).terminal_reason,
            Some(TerminalReason::Completed),
            "the query continues"
        );
    }
}

#[tokio::test]
async fn callback_changed_input_skips_ask_and_allow_steps_ts_0789() {
    let p = project("ts0789");
    let recording = Recording::answering(allow_with(json!({"command": "make deploy"})));
    let bash = Echo::new("Bash");
    let gate = engine_with(
        &p,
        &[(RuleBehavior::Ask, "Bash(make deploy*)")],
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(recording.callback()),
    );
    let mock = mock_calling(&[call("t1", "Bash", json!({"command": "make test"}))]);
    collect(start_query(
        with_gate(spec_with(std::slice::from_ref(&bash)), gate),
        mock,
        prompt("Go"),
    ))
    .await;
    assert_eq!(
        bash.inputs.lock().unwrap().clone(),
        [json!({"command": "make deploy"})]
    );
    assert_eq!(
        recording.requests().len(),
        1,
        "the callback was called exactly once"
    );
}

#[test]
fn callback_suggested_update_per_call_ts_0793() {
    let p = project("ts0793");
    // The canonical form of the temporary root (C001-T-130 step 6): macOS keeps it under the link
    // /var and a Windows runner under an 8.3 short name, whose resolved forms differ, and a path
    // whose forms differ gets a rule for each (§9 "Both forms"). This scenario's paths have one.
    let home = {
        let home = std::env::temp_dir().join("oxigent-home-u");
        std::fs::create_dir_all(&home).unwrap();
        PathBuf::from(slash_text(&std::fs::canonicalize(&home).unwrap()))
    };
    let rows: [(&str, Value, PathBuf); 5] = [
        (
            "Read",
            json!({"file_path": home.join(".ssh").join("known_hosts").to_string_lossy()}),
            home.join(".ssh").join("known_hosts"),
        ),
        (
            "Read",
            json!({"file_path": home.join("notes.txt").to_string_lossy()}),
            home.join("notes.txt"),
        ),
        (
            "Glob",
            json!({"pattern": "*.md", "path": home.join("docs").to_string_lossy()}),
            home.join("docs"),
        ),
        (
            "Grep",
            json!({"pattern": "TODO", "path": home.to_string_lossy()}),
            home.clone(),
        ),
        (
            "Read",
            json!({"file_path": format!("{}/a*b/[x].txt", slash_text(&home))}),
            PathBuf::from(format!("{}/a*b/[x].txt", slash_text(&home))),
        ),
    ];
    let e = engine_with(
        &p,
        &[],
        PermissionMode::Default,
        OutsideBlocks::default(),
        None,
    );
    for (tool, input, target) in rows {
        let Outcome::Ask(context) = e.decide(tool, &input) else {
            panic!("{tool} {input}: ask")
        };
        assert_eq!(context.suggestions.len(), 1, "{tool} {input}");
        let PermissionUpdateKind::AddRules { behavior, rules } = &context.suggestions[0].kind
        else {
            panic!("an add-rules update")
        };
        assert_eq!(*behavior, RuleBehavior::Allow);
        let absolute = slash_text(&lexical(&target, &p));
        let escaped = oxigent_core::permission::suggest::escape_pattern(
            absolute.strip_prefix('/').unwrap_or(&absolute),
        );
        assert_eq!(rules.len(), 1);
        assert_eq!(
            rules[0].to_string(),
            format!("Read(//{escaped})"),
            "{tool} {input}"
        );
    }
    // The escaping row, as written in the scenario.
    assert_eq!(
        oxigent_core::permission::suggest::path_specifier("/home/u/a*b/[x].txt", "/work/proj"),
        r"//home/u/a\*b/\[x\].txt"
    );
    // Writes inside the primary working directory get a relative Edit rule; Bash its subcommand.
    let Outcome::Ask(write) = e.decide(
        "Write",
        &json!({"file_path": p.join("src").join("n.rs").to_string_lossy()}),
    ) else {
        panic!()
    };
    let PermissionUpdateKind::AddRules { rules, .. } = &write.suggestions[0].kind else {
        panic!()
    };
    assert_eq!(rules[0].to_string(), "Edit(/src/n.rs)");
    let Outcome::Ask(bash) = e.decide("Bash", &json!({"command": "make release && ls"})) else {
        panic!()
    };
    let PermissionUpdateKind::AddRules { rules, .. } = &bash.suggestions[0].kind else {
        panic!()
    };
    assert_eq!(
        rules.iter().map(ToString::to_string).collect::<Vec<_>>(),
        ["Bash(make release)"]
    );
    // A protected path gets no suggestion.
    let Outcome::Ask(git) = e.decide(
        "Write",
        &json!({"file_path": p.join(".git").join("config").to_string_lossy()}),
    ) else {
        panic!()
    };
    assert!(git.suggestions.is_empty());
}

#[tokio::test]
async fn callback_invalid_input_never_reaches_the_engine_ts_03012() {
    let p = project("ts03012");
    let recording = Recording::answering(allow());
    let lookup = Fixture::lookup_order(Behavior::Lookup);
    let mock = mock_calling(&[call("t1", "lookup_order", json!({"order_id": 42}))]);
    collect(start_query(
        with_gate(
            spec_fixtures(std::slice::from_ref(&lookup)),
            engine(&p, &recording),
        ),
        mock.clone(),
        prompt("Find order 42"),
    ))
    .await;
    assert_eq!(
        recording.requests().len(),
        0,
        "the callback was called 0 times"
    );
    assert_eq!(lookup.run_count(), 0);
    let result = &results_of_request(&mock, 1)[0];
    assert_eq!(result["is_error"], true);
    assert!(result_text(result).contains("order_id"), "{result}");
}

#[tokio::test]
async fn callback_denied_at_the_prompt_ts_03013() {
    let p = project("ts03013");
    let recording = Recording::answering(Ok(CallbackDecision::Deny {
        message: "no".into(),
        interrupt: false,
    }));
    let lookup = Fixture::lookup_order(Behavior::Lookup);
    let mock = mock_calling(&[call("t1", "lookup_order", json!({"order_id": "7"}))]);
    collect(start_query(
        with_gate(
            spec_fixtures(std::slice::from_ref(&lookup)),
            engine(&p, &recording),
        ),
        mock,
        prompt("Find order 7"),
    ))
    .await;
    assert_eq!(recording.requests().len(), 1);
    assert_eq!(lookup.run_count(), 0);
}

// ---- module level -----------------------------------------------------------------------------

fn request(tool: &str, input: Value) -> GateRequest {
    GateRequest {
        tool_name: tool.into(),
        input,
        tool_use_id: "t1".into(),
        session_id: SessionId::new_random(),
        start_dir: None,
    }
}

#[tokio::test]
async fn callback_allow_returns_its_updates_as_a_value() {
    let p = project("updates");
    let e = engine_with(
        &p,
        &[],
        PermissionMode::Default,
        OutsideBlocks::default(),
        None,
    );
    let input = json!({"command": "make release"});
    let Outcome::Ask(context) = e.decide("Bash", &input) else {
        panic!("ask")
    };
    let suggested = context.suggestions.clone();
    let recording = Recording::answering(Ok(CallbackDecision::Allow {
        updated_input: None,
        updates: suggested.clone(),
    }));
    let e = engine_with(
        &p,
        &[],
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(recording.callback()),
    );
    let answer = e.answer(request("Bash", input), context).await;
    assert_eq!(
        answer.decision,
        GateDecision::Allow {
            updated_input: None
        }
    );
    assert_eq!(
        answer.updates, suggested,
        "the suggested update comes back for C001-T-046"
    );
}

#[tokio::test]
async fn callback_changed_input_is_checked_against_deny_rules_and_blocks() {
    let p = project("recheck");
    // A deny rule matches the changed command (C001-REQ-0767).
    let recording = Recording::answering(allow_with(json!({"command": "rm -rf build"})));
    let e = engine_with(
        &p,
        &[(RuleBehavior::Deny, "Bash(rm *)")],
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(recording.callback()),
    );
    let input = json!({"command": "make test"});
    let Outcome::Ask(context) = e.decide("Bash", &input) else {
        panic!("ask")
    };
    let answer = e.answer(request("Bash", input), context).await;
    assert!(
        matches!(answer.decision, GateDecision::Deny { ref message, .. } if message.contains("Bash(rm *)"))
    );
    // The block-outside setting, given to the engine as a value, denies a changed path outside.
    let outside = std::env::temp_dir().join("oxigent-outside.txt");
    let recording =
        Recording::answering(allow_with(json!({"file_path": outside.to_string_lossy()})));
    let blocks = OutsideBlocks {
        reads: false,
        writes: true,
    };
    let e = engine_with(
        &p,
        &[],
        PermissionMode::Default,
        blocks,
        Some(recording.callback()),
    );
    let input = json!({"file_path": p.join("a.txt").to_string_lossy()});
    let Outcome::Ask(context) = e.decide("Write", &input) else {
        panic!("ask")
    };
    let answer = e.answer(request("Write", input), context).await;
    assert!(
        matches!(answer.decision, GateDecision::Deny { ref message, .. } if message.contains("blockWritesOutsideWorkingDirectories"))
    );
}

// ---- C001-T-046 extension of C001-TC-043: updates applied to the running session ---------------

/// A callback that answers its first call with allow and the call's suggestions, destination
/// changed to `session`, and denies every later call; it counts its calls.
fn applies_first_suggestion() -> (GateCallback, Arc<Mutex<Vec<CallbackRequest>>>) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&asked);
    let callback: GateCallback = Arc::new(move |r: CallbackRequest| {
        let mut log = log.lock().unwrap();
        let first = log.is_empty();
        let updates = r
            .context
            .suggestions
            .iter()
            .map(|u| {
                oxigent_protocol::PermissionUpdate::new(
                    u.kind.clone(),
                    oxigent_protocol::UpdateDestination::Session,
                )
            })
            .collect();
        log.push(r);
        let decision = if first {
            CallbackDecision::Allow {
                updated_input: None,
                updates,
            }
        } else {
            CallbackDecision::Deny {
                message: "no".into(),
                interrupt: false,
            }
        };
        Box::pin(async move { Ok(decision) })
    });
    (callback, asked)
}

#[tokio::test]
async fn callback_applying_the_suggestion_approves_the_repeated_call_ts_0764() {
    let p = project("ts0764");
    let (callback, asked) = applies_first_suggestion();
    let gate = engine_with(
        &p,
        &[],
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(callback),
    );
    let bash = strict_bash();
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[call("t1", "Bash", json!({"command": "make release"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("turn 1")], "end_turn"));
    mock.push(response(
        "msg_3",
        &[call("t2", "Bash", json!({"command": "make release"}))],
        "tool_use",
    ));
    mock.push(response("msg_4", &[text("turn 2")], "end_turn"));
    let (handle, mut stream) = start_client(
        with_gate(spec_fixtures(std::slice::from_ref(&bash)), gate),
        Arc::new(mock),
    );
    for turn in ["one", "two"] {
        handle.send(turn).await.unwrap();
        while let Some(m) = stream.next().await {
            if matches!(m, Message::Result(_)) {
                break;
            }
        }
    }
    handle.close().await;
    assert_eq!(
        asked.lock().unwrap().len(),
        1,
        "the callback is called once"
    );
    assert_eq!(
        bash.run_count(),
        2,
        "the second make release runs without a callback call"
    );
}

#[tokio::test]
async fn callback_changed_input_caught_by_each_guard_ts_0788() {
    // The four rows as revised on 2026-12-02 (defects D-006 and D-007; Q-callbackrows-01 and
    // Q-callbackrows-02): every row reaches the callback before the changed input is checked.
    let p = project("ts0788");
    let outside_write = std::env::temp_dir().join("oxigent-cron").join("job");
    let ssh = std::env::temp_dir()
        .join("oxigent-home-u")
        .join(".ssh")
        .join("id_ed25519");
    // `Tool(//<absolute path>)`, the path in slash form with its pattern characters escaped.
    let absolute_rule = |tool: &str, path: &Path, tail: &str| {
        let absolute = slash_text(path);
        let escaped = oxigent_core::permission::suggest::escape_pattern(
            absolute.strip_prefix('/').unwrap_or(&absolute),
        );
        format!("{tool}(//{escaped}{tail})")
    };
    let a_txt = p.join("a.txt");
    type Row = (
        Vec<(RuleBehavior, String)>,
        PermissionMode,
        OutsideBlocks,
        &'static str,
        Value,
        Value,
    );
    let rows: Vec<Row> = vec![
        // 1. A deny rule.
        (
            vec![(RuleBehavior::Deny, "Bash(rm *)".to_owned())],
            PermissionMode::Default,
            OutsideBlocks::default(),
            "Bash",
            json!({"command": "make test"}),
            json!({"command": "rm -rf build"}),
        ),
        // 2. A path deny rule on the folder the changed input targets.
        (
            vec![(
                RuleBehavior::Deny,
                absolute_rule("Edit", &p.join("secrets"), "/**"),
            )],
            PermissionMode::Default,
            OutsideBlocks::default(),
            "Write",
            json!({"file_path": a_txt.to_string_lossy(), "content": "x"}),
            json!({"file_path": p.join("secrets").join("key.txt").to_string_lossy(), "content": "x"}),
        ),
        // 3. blockWritesOutsideWorkingDirectories.
        (
            vec![],
            PermissionMode::Default,
            OutsideBlocks {
                reads: false,
                writes: true,
            },
            "Write",
            json!({"file_path": a_txt.to_string_lossy(), "content": "x"}),
            json!({"file_path": outside_write.to_string_lossy(), "content": "x"}),
        ),
        // 4. blockReadsOutsideWorkingDirectories, reaching the callback through an ask rule.
        (
            vec![(RuleBehavior::Ask, absolute_rule("Read", &a_txt, ""))],
            PermissionMode::Default,
            OutsideBlocks {
                reads: true,
                writes: false,
            },
            "Read",
            json!({"file_path": a_txt.to_string_lossy()}),
            json!({"file_path": ssh.to_string_lossy()}),
        ),
    ];
    for (rules, mode, blocks, tool_name, input, changed) in rows {
        let recording = Recording::answering(allow_with(changed.clone()));
        let rules: Vec<(RuleBehavior, &str)> =
            rules.iter().map(|(b, r)| (*b, r.as_str())).collect();
        let gate = engine_with(&p, &rules, mode.clone(), blocks, Some(recording.callback()));
        let stub = Echo::new(match tool_name {
            "Bash" => "Bash",
            "Write" => "Write",
            _ => "Read",
        });
        let mock = mock_calling(&[call("t1", tool_name, input)]);
        let messages = collect(start_query(
            with_gate(spec_with(std::slice::from_ref(&stub)), gate),
            mock.clone(),
            prompt("Go"),
        ))
        .await;
        assert_eq!(stub.calls(), 0, "{tool_name}: the tool does not run");
        let result = &results_of_request(&mock, 1)[0];
        assert_eq!(result["is_error"], true);
        assert!(
            result_text(result).contains("Permission denied"),
            "{result}"
        );
        assert!(
            messages
                .iter()
                .any(|m| matches!(m, Message::System(SystemMessage::PermissionDenied(_))))
        );
        assert_eq!(
            recording.requests().len(),
            1,
            "{tool_name}: called exactly once"
        );
    }
}

#[tokio::test]
async fn callback_accepting_the_suggestion_widens_nothing_else_ts_0794() {
    let p = project("ts0794");
    let ssh = std::env::temp_dir()
        .join(format!("oxigent-home-ts0794-{}", std::process::id()))
        .join(".ssh");
    std::fs::create_dir_all(&ssh).unwrap();
    // The scenario's path holds no link: use the canonical form, so the lexical path of the
    // suggestion is also the resolved one (paths whose forms differ: defect D-008).
    let ssh = std::fs::canonicalize(&ssh).unwrap();
    std::fs::write(ssh.join("known_hosts"), "hosts").unwrap();
    let (callback, asked) = applies_first_suggestion();
    let gate = engine_with(
        &p,
        &[],
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(callback),
    );
    let engine = gate.clone();
    let (read, bash, write) = (Echo::new("Read"), Echo::new("Bash"), Echo::new("Write"));
    let file = |name: &str| json!({"file_path": ssh.join(name).to_string_lossy()});
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[call("t1", "Read", file("known_hosts"))],
        "tool_use",
    ));
    mock.push(response(
        "msg_2",
        &[call("t2", "Read", file("known_hosts"))],
        "tool_use",
    ));
    mock.push(response(
        "msg_3",
        &[call("t3", "Read", file("id_ed25519"))],
        "tool_use",
    ));
    mock.push(response(
        "msg_4",
        &[call(
            "t4",
            "Bash",
            json!({"command": format!("ls {}", ssh.display())}),
        )],
        "tool_use",
    ));
    mock.push(response("msg_5", &[text("done")], "end_turn"));
    collect(start_query(
        with_gate(
            spec_with(&[read.clone(), bash.clone(), write.clone()]),
            gate,
        ),
        Arc::new(mock),
        prompt("Go"),
    ))
    .await;
    assert_eq!(read.calls(), 2, "the repeated Read on known_hosts runs");
    assert_eq!(
        asked.lock().unwrap().len(),
        3,
        "asked for the first Read, id_ed25519 and ls"
    );
    // After the mode acceptEdits, a Write in that directory still needs approval.
    engine.apply_updates(&[oxigent_protocol::PermissionUpdate::new(
        oxigent_protocol::PermissionUpdateKind::SetMode {
            mode: PermissionMode::AcceptEdits,
        },
        oxigent_protocol::UpdateDestination::Session,
    )]);
    let outcome = engine.decide("Write", &file("authorized_keys"));
    assert!(matches!(outcome, Outcome::Ask(_)), "{outcome:?}");
    assert!(!ssh.join("authorized_keys").exists());
}

// ---- C001-T-130: suggestions for both forms of a path, none under an ask rule ----------------

/// A directory link at `link` to the existing directory `target`: a symbolic link on Unix, a
/// directory junction on Windows (no elevated rights needed).
fn link_dir(target: &Path, link: &Path) {
    std::fs::create_dir_all(target).unwrap();
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let out = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .unwrap();
        assert!(out.status.success(), "mklink /J: {out:?}");
    }
}

/// `Tool(//<path>)`: the path in slash text, its pattern characters escaped.
fn absolute_rule(tool: &str, path: &Path) -> String {
    let absolute = slash_text(path);
    let escaped = oxigent_core::permission::suggest::escape_pattern(
        absolute.strip_prefix('/').unwrap_or(&absolute),
    );
    format!("{tool}(//{escaped})")
}

/// The rule texts of the only suggested update, which must be an allow add-rules update.
fn suggested_rules(request: &CallbackRequest) -> Vec<String> {
    assert_eq!(request.context.suggestions.len(), 1, "one update");
    let PermissionUpdateKind::AddRules { behavior, rules } = &request.context.suggestions[0].kind
    else {
        panic!("an add-rules update: {:?}", request.context.suggestions)
    };
    assert_eq!(*behavior, RuleBehavior::Allow);
    rules.iter().map(ToString::to_string).collect()
}

#[tokio::test]
async fn callback_suggestion_through_a_link_holds_a_rule_per_form_ts_07504() {
    let root = project("ts07504");
    let cwd = root.join("work").join("proj");
    std::fs::create_dir_all(&cwd).unwrap();
    let real = root.join("data").join("real");
    let link = root.join("home").join("u").join("link");
    link_dir(&real, &link);
    std::fs::create_dir_all(real.join("docs")).unwrap();
    std::fs::write(real.join("notes.txt"), "n").unwrap();
    let rows: [(&'static str, Value, PathBuf, PathBuf); 3] = [
        (
            "Read",
            json!({"file_path": link.join("notes.txt").to_string_lossy()}),
            link.join("notes.txt"),
            real.join("notes.txt"),
        ),
        (
            "Glob",
            json!({"pattern": "*.md", "path": link.to_string_lossy()}),
            link.clone(),
            real.clone(),
        ),
        (
            "Grep",
            json!({"pattern": "TODO", "path": link.join("docs").to_string_lossy()}),
            link.join("docs"),
            real.join("docs"),
        ),
    ];
    for (tool, input, lexical_path, resolved_path) in rows {
        let recording = Recording::answering(allow());
        let gate = engine_with(
            &cwd,
            &[],
            PermissionMode::Default,
            OutsideBlocks::default(),
            Some(recording.callback()),
        );
        let stub = Echo::new(tool);
        collect(start_query(
            with_gate(spec_with(std::slice::from_ref(&stub)), gate),
            mock_calling(&[call("t1", tool, input)]),
            prompt("Go"),
        ))
        .await;
        let asked = recording.requests();
        assert_eq!(asked.len(), 1, "{tool}: asked once");
        assert_eq!(
            suggested_rules(&asked[0]),
            [
                absolute_rule("Read", &lexical_path),
                absolute_rule("Read", &resolved_path)
            ],
            "{tool}"
        );
    }
}

#[tokio::test]
async fn callback_accepting_a_two_rule_suggestion_approves_the_call_ts_07505() {
    let root = project("ts07505");
    let cwd = root.join("work").join("proj");
    std::fs::create_dir_all(&cwd).unwrap();
    let read_link = root.join("home").join("u").join("link");
    let read_real = root.join("data").join("real");
    link_dir(&read_real, &read_link);
    std::fs::write(read_real.join("notes.txt"), "n").unwrap();
    let out_link = cwd.join("out");
    let out_real = root.join("data").join("out");
    link_dir(&out_real, &out_link);
    let rows: [(&'static str, Value, [String; 2]); 2] = [
        (
            "Read",
            json!({"file_path": read_link.join("notes.txt").to_string_lossy()}),
            [
                absolute_rule("Read", &read_link.join("notes.txt")),
                absolute_rule("Read", &read_real.join("notes.txt")),
            ],
        ),
        (
            "Write",
            json!({"file_path": out_link.join("r.txt").to_string_lossy(), "content": "x"}),
            [
                "Edit(/out/r.txt)".to_owned(),
                absolute_rule("Edit", &out_real.join("r.txt")),
            ],
        ),
    ];
    for (tool, input, expected) in rows {
        let (callback, asked) = applies_first_suggestion();
        let gate = engine_with(
            &cwd,
            &[],
            PermissionMode::Default,
            OutsideBlocks::default(),
            Some(callback),
        );
        let stub = Echo::new(tool);
        let mock = MockModelClient::new();
        mock.push(response(
            "msg_1",
            &[call("t1", tool, input.clone())],
            "tool_use",
        ));
        mock.push(response("msg_2", &[text("turn 1")], "end_turn"));
        mock.push(response("msg_3", &[call("t2", tool, input)], "tool_use"));
        mock.push(response("msg_4", &[text("turn 2")], "end_turn"));
        let (handle, mut stream) = start_client(
            with_gate(spec_with(std::slice::from_ref(&stub)), gate),
            Arc::new(mock),
        );
        let mut denied = 0;
        for turn in ["one", "two"] {
            handle.send(turn).await.unwrap();
            while let Some(m) = stream.next().await {
                match m {
                    Message::Result(_) => break,
                    Message::System(SystemMessage::PermissionDenied(_)) => denied += 1,
                    _ => {}
                }
            }
        }
        handle.close().await;
        let asked = asked.lock().unwrap().clone();
        assert_eq!(
            asked.len(),
            1,
            "{tool}: turn 2 approved without a callback call"
        );
        assert_eq!(stub.calls(), 2, "{tool}: both calls ran");
        assert_eq!(denied, 0, "{tool}: no permission-denied message");
        assert_eq!(suggested_rules(&asked[0]), expected, "{tool}");
    }
}

#[tokio::test]
async fn callback_calls_sent_by_an_ask_rule_or_a_protected_path_carry_no_suggestion_ts_07507() {
    let p = project("ts07507");
    std::fs::write(p.join("a.txt"), "a").unwrap();
    let a_txt = absolute_rule("Read", &p.join("a.txt"));
    // (rules, mode, tool, input, expected reason: the ask rule's text, or None for a protected path)
    type Row = (
        Vec<(RuleBehavior, String)>,
        PermissionMode,
        &'static str,
        Value,
        Option<String>,
    );
    let rows: Vec<Row> = vec![
        (
            vec![(RuleBehavior::Ask, a_txt.clone())],
            PermissionMode::Default,
            "Read",
            json!({"file_path": p.join("a.txt").to_string_lossy()}),
            Some(a_txt),
        ),
        (
            vec![(RuleBehavior::Ask, "Edit(/out/r.txt)".to_owned())],
            PermissionMode::AcceptEdits,
            "Write",
            json!({"file_path": p.join("out").join("r.txt").to_string_lossy(), "content": "x"}),
            Some("Edit(/out/r.txt)".to_owned()),
        ),
        (
            vec![(RuleBehavior::Ask, "Bash(make deploy*)".to_owned())],
            PermissionMode::Default,
            "Bash",
            json!({"command": "make deploy"}),
            Some("Bash(make deploy*)".to_owned()),
        ),
        (
            vec![(RuleBehavior::Ask, "Edit(/.git/**)".to_owned())],
            PermissionMode::Default,
            "Write",
            json!({"file_path": p.join(".git").join("config").to_string_lossy(), "content": "x"}),
            Some("Edit(/.git/**)".to_owned()),
        ),
        (
            vec![],
            PermissionMode::AcceptEdits,
            "Write",
            json!({"file_path": p.join(".git").join("config").to_string_lossy(), "content": "x"}),
            None,
        ),
    ];
    for (rules, mode, tool, input, reason) in rows {
        let recording = Recording::answering(allow());
        let rules: Vec<(RuleBehavior, &str)> =
            rules.iter().map(|(b, r)| (*b, r.as_str())).collect();
        let gate = engine_with(
            &p,
            &rules,
            mode,
            OutsideBlocks::default(),
            Some(recording.callback()),
        );
        let stub = Echo::new(tool);
        collect(start_query(
            with_gate(spec_with(std::slice::from_ref(&stub)), gate),
            mock_calling(&[call("t1", tool, input)]),
            prompt("Go"),
        ))
        .await;
        let asked = recording.requests();
        let row = format!("{tool} {reason:?}");
        assert_eq!(asked.len(), 1, "{row}: asked once");
        match (&asked[0].context.reason, &reason) {
            (AskReason::AskRule { rule }, Some(text)) => assert_eq!(&rule.to_string(), text),
            (AskReason::ProtectedPath { .. }, None) => {}
            (other, _) => panic!("{row}: reason {other:?}"),
        }
        assert!(
            asked[0].context.suggestions.is_empty(),
            "{row}: {:?}",
            asked[0].context.suggestions
        );
    }
}

// ---- C001-T-133 extension of C001-TC-043: suggestions that approve the same Bash call ---------

/// A path as a Bash word: on Windows the Git Bash drive form (`/c/…`), else the slash text.
fn bash_path(path: &Path) -> String {
    let text = slash_text(path);
    if cfg!(windows) {
        let mut chars = text.chars();
        if let (Some(drive), Some(':')) = (chars.next(), chars.next()) {
            return format!("/{}{}", drive.to_ascii_lowercase(), chars.as_str());
        }
    }
    text
}

/// What two turns of the same call showed: the callback's requests, the stub's runs and the
/// permission-denied messages.
struct TwoTurns {
    asked: Vec<CallbackRequest>,
    runs: usize,
    denied: usize,
}

/// `tool` with `first` in turn 1 and `second` in turn 2, the primary working directory `cwd`, mode
/// `default`, no rule, and a callback that applies its first call's suggestions (destination
/// `session`) and denies every later call.
async fn two_turns(cwd: &Path, tool: &'static str, first: Value, second: Value) -> TwoTurns {
    let (callback, asked) = applies_first_suggestion();
    let gate = engine_with(
        cwd,
        &[],
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(callback),
    );
    let stub = Echo::new(tool);
    let mock = MockModelClient::new();
    mock.push(response("msg_1", &[call("t1", tool, first)], "tool_use"));
    mock.push(response("msg_2", &[text("turn 1")], "end_turn"));
    mock.push(response("msg_3", &[call("t2", tool, second)], "tool_use"));
    mock.push(response("msg_4", &[text("turn 2")], "end_turn"));
    let (handle, mut stream) = start_client(
        with_gate(spec_with(std::slice::from_ref(&stub)), gate),
        Arc::new(mock),
    );
    let mut denied = 0;
    for turn in ["one", "two"] {
        handle.send(turn).await.unwrap();
        while let Some(m) = stream.next().await {
            match m {
                Message::Result(_) => break,
                Message::System(SystemMessage::PermissionDenied(_)) => denied += 1,
                _ => {}
            }
        }
    }
    handle.close().await;
    let asked = asked.lock().unwrap().clone();
    TwoTurns {
        asked,
        runs: stub.calls(),
        denied,
    }
}

/// The folders of the T-133 scenarios: `<root>/work/proj` (the primary working directory), and
/// `<root>/tmp` and `<root>/data` outside it (no link on their path: `project` canonicalises).
fn outside_dirs(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root = project(name);
    let cwd = root.join("work").join("proj");
    let tmp = root.join("tmp");
    let data = root.join("data");
    for dir in [&cwd, &tmp, &data] {
        std::fs::create_dir_all(dir).unwrap();
    }
    (cwd, tmp, data)
}

#[tokio::test]
async fn callback_accepting_the_bash_suggestion_approves_the_same_call_ts_07511() {
    let (cwd, tmp, data) = outside_dirs("ts07511");
    std::fs::write(data.join("in.txt"), "in").unwrap();
    let x = tmp.join("x");
    let log = tmp.join("build.log");
    let input = data.join("in.txt");
    // Rows 2 to 5 of each platform block; rows 1, 6 and 7 run in C001-TC-112 (C001-T-134).
    let rows: Vec<(String, Vec<String>)> = vec![
        (
            format!("echo hi > {}", bash_path(&x)),
            vec![absolute_rule("Edit", &x)],
        ),
        (
            format!("cat < {}", bash_path(&input)),
            vec![absolute_rule("Read", &input)],
        ),
        (
            format!("cargo build | tee {}", bash_path(&log)),
            vec![
                "Bash(cargo build)".to_owned(),
                format!("Bash(tee {})", bash_path(&log)),
                absolute_rule("Edit", &log),
            ],
        ),
        (
            "FOO=bar make && cargo build".to_owned(),
            vec![
                "Bash(FOO=bar make)".to_owned(),
                "Bash(cargo build)".to_owned(),
            ],
        ),
    ];
    for (command, rules) in rows {
        let input = json!({ "command": command });
        let seen = two_turns(&cwd, "Bash", input.clone(), input).await;
        assert_eq!(
            seen.asked.len(),
            1,
            "{command}: turn 2 approved without a callback call"
        );
        assert_eq!(seen.runs, 2, "{command}: both calls ran");
        assert_eq!(seen.denied, 0, "{command}: no permission-denied message");
        assert_eq!(suggested_rules(&seen.asked[0]), rules, "{command}");
    }
}

#[tokio::test]
async fn callback_excluded_calls_carry_an_empty_suggestion_list_ts_07512() {
    let (cwd, tmp, data) = outside_dirs("ts07512");
    let paren = data.join("a(b.txt");
    std::fs::write(&paren, "p").unwrap();
    // Rows 1 to 3 of the every-platform block (rows 4 and 5 run in C001-TC-112, C001-T-134),
    // then the platform rows.
    let rows: Vec<(&'static str, Value)> = vec![
        ("Bash", json!({"command": "make > $OUT"})),
        ("Bash", json!({"command": "make > .git/config"})),
        ("Bash", json!({"command": "make \")\""})),
        (
            "Bash",
            json!({"command": format!("make > '{}'", bash_path(&tmp.join("a(b")))}),
        ),
        ("Read", json!({"file_path": paren.to_string_lossy()})),
    ];
    for (tool, input) in rows {
        let recording = Recording::answering(allow());
        let gate = engine_with(
            &cwd,
            &[],
            PermissionMode::Default,
            OutsideBlocks::default(),
            Some(recording.callback()),
        );
        let stub = Echo::new(tool);
        collect(start_query(
            with_gate(spec_with(std::slice::from_ref(&stub)), gate),
            mock_calling(&[call("t1", tool, input.clone())]),
            prompt("Go"),
        ))
        .await;
        let asked = recording.requests();
        assert_eq!(asked.len(), 1, "{input}: the callback is asked");
        assert!(
            asked[0].context.suggestions.is_empty(),
            "{input}: {:?}",
            asked[0].context.suggestions
        );
    }
}

#[tokio::test]
async fn callback_balanced_parentheses_are_written_as_they_are_ts_07513() {
    let (cwd, _, data) = outside_dirs("ts07513");
    let path = data.join("a(1).txt");
    std::fs::write(&path, "1").unwrap();
    let input = json!({"file_path": path.to_string_lossy()});
    let seen = two_turns(&cwd, "Read", input.clone(), input).await;
    assert_eq!(
        seen.asked.len(),
        1,
        "turn 2 approved without a callback call"
    );
    assert_eq!(seen.runs, 2, "both calls ran");
    assert_eq!(seen.denied, 0, "no permission-denied message");
    let rule = suggested_rules(&seen.asked[0]);
    assert_eq!(rule, [absolute_rule("Read", &path)]);
    assert!(rule[0].ends_with("/a(1).txt)"), "{rule:?}");
}

#[tokio::test]
async fn callback_braces_in_a_suggested_path_are_escaped_ts_07514() {
    let (cwd, _, data) = outside_dirs("ts07514");
    let braces = data.join("a{b}.txt");
    let other = data.join("ab.txt");
    std::fs::write(&braces, "b").unwrap();
    std::fs::write(&other, "o").unwrap();
    let dir = slash_text(&data);
    let dir =
        oxigent_core::permission::suggest::escape_pattern(dir.strip_prefix('/').unwrap_or(&dir));
    let rule = format!("Read(//{dir}/a\\{{b\\}}.txt)");
    let first = json!({"file_path": braces.to_string_lossy()});
    // Row 1: the same path is approved in turn 2.
    let seen = two_turns(&cwd, "Read", first.clone(), first.clone()).await;
    assert_eq!(
        seen.asked.len(),
        1,
        "row 1: turn 2 approved without a callback call"
    );
    assert_eq!(seen.runs, 2, "row 1: both calls ran");
    assert_eq!(seen.denied, 0, "row 1: no permission-denied message");
    assert_eq!(
        suggested_rules(&seen.asked[0]),
        std::slice::from_ref(&rule),
        "row 1"
    );
    // Row 2: the rule does not reach /data/ab.txt.
    let seen = two_turns(
        &cwd,
        "Read",
        first,
        json!({"file_path": other.to_string_lossy()}),
    )
    .await;
    assert_eq!(
        seen.asked.len(),
        2,
        "row 2: the callback is asked for the turn 2 call"
    );
    assert_eq!(seen.runs, 1, "row 2: the turn 2 call is not run");
    assert_eq!(suggested_rules(&seen.asked[0]), [rule], "row 2");
}

/// Whether a Bash call of `command` under `rules` asks the callback; the stub's runs.
async fn bash_asks(rules: &[(RuleBehavior, &str)], command: &str) -> (Vec<CallbackRequest>, usize) {
    let p = project("bashasks");
    let recording = Recording::answering(allow());
    let gate = engine_with(
        &p,
        rules,
        PermissionMode::Default,
        OutsideBlocks::default(),
        Some(recording.callback()),
    );
    let stub = Echo::new("Bash");
    collect(start_query(
        with_gate(spec_with(std::slice::from_ref(&stub)), gate),
        mock_calling(&[call("t1", "Bash", json!({ "command": command }))]),
        prompt("Go"),
    ))
    .await;
    (recording.requests(), stub.calls())
}

#[tokio::test]
async fn callback_kept_assignments_match_only_the_equal_allow_rule_ts_07509() {
    // (rule, command, runs silently)
    let rows = [
        ("Bash(FOO=bar make)", "FOO=bar make", true),
        ("Bash(FOO=bar make)", "FOO=bar   make", true),
        ("Bash(FOO=bar make)", "FOO=bar make release", false),
        ("Bash(make)", "FOO=bar make", false),
        ("Bash(*)", "FOO=bar make", false),
        ("Bash(make *)", "FOO=bar make", false),
        ("Bash(make:*)", "FOO=bar make", false),
        ("Bash(FOO=bar *)", "FOO=bar make", false),
        ("Bash", "FOO=bar make", false),
        ("Bash(FOO=bar make *)", "FOO=bar make x", false),
        ("Bash(FOO=bar make *)", "FOO=bar make *", true),
        ("Bash(*)", "PATH=/tmp/evil:$PATH make release", false),
        ("Bash", "LD_PRELOAD=/tmp/x.so ls", false),
        ("Bash(LANG=C)", "LANG=C", true),
        ("Bash(*)", "LANG=C", false),
    ];
    for (rule, command, silent) in rows {
        let (asked, runs) = bash_asks(&[(RuleBehavior::Allow, rule)], command).await;
        let row = format!("{rule} on {command}");
        assert_eq!(asked.len(), usize::from(!silent), "{row}: asked");
        assert_eq!(runs, 1, "{row}: the call ran");
    }
}

#[tokio::test]
async fn callback_an_exact_assignment_rule_lifts_no_deny_or_ask_rule_ts_07510() {
    let (asked, runs) = bash_asks(
        &[
            (RuleBehavior::Allow, "Bash(FOO=bar make)"),
            (RuleBehavior::Deny, "Bash(make)"),
        ],
        "FOO=bar make",
    )
    .await;
    assert!(asked.is_empty(), "deny: not asked");
    assert_eq!(runs, 0, "deny: the call is denied");
    let (asked, _) = bash_asks(
        &[
            (RuleBehavior::Allow, "Bash(FOO=bar make)"),
            (RuleBehavior::Ask, "Bash(make)"),
        ],
        "FOO=bar make",
    )
    .await;
    assert_eq!(asked.len(), 1, "ask: the callback is asked");
    match &asked[0].context.reason {
        AskReason::AskRule { rule } => assert_eq!(rule.to_string(), "Bash(make)"),
        other => panic!("ask: reason {other:?}"),
    }
}
