//! Module-level part of C001-TC-020 (C001-T-022): the dispatcher called directly with test-tool
//! calls. Read-only calls run concurrently, mutating calls one at a time in call order; one
//! result per call in call order; handler errors and panics become error results; a cancelled
//! handler's future is dropped. The handlers here are runtime-level twins of the C001-T-021
//! doubles (the public-trait doubles need the facade, which C001-T-113 drives).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::gate::{
    AllowAll, CallbackDecision, CallbackRequest, GateCallback, PermissionGate,
};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::RuleSet;
use oxigent_core::tools::dispatch::{
    CallContext, CallOutput, DispatchTool, Dispatcher, ToolCall, ToolHandler,
};
use oxigent_core::tools::schema::compile;
use oxigent_model::seam::BoxFuture;
use oxigent_protocol::{SessionId, ToolErrorKind, ToolResultContent};
use serde_json::{Value, json};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

/// Blocks until released or cancelled; records starts, the peak of concurrent calls and drops.
struct Blocking {
    name: &'static str,
    read_only: bool,
    release: watch::Receiver<bool>,
    running: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
    started: Arc<Mutex<Vec<String>>>,
    dropped: Arc<AtomicUsize>,
}

struct DropFlag(Arc<AtomicUsize>);
impl Drop for DropFlag {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

impl ToolHandler for Blocking {
    fn name(&self) -> &str {
        self.name
    }
    fn read_only(&self) -> bool {
        self.read_only
    }
    fn call(
        &self,
        _input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let mut release = self.release.clone();
        let (running, peak, started) = (
            self.running.clone(),
            self.peak.clone(),
            self.started.clone(),
        );
        let flag = DropFlag(self.dropped.clone());
        Box::pin(async move {
            let _flag = flag;
            started.lock().unwrap().push(ctx.tool_use_id.clone());
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now, Ordering::SeqCst);
            let _ = release.wait_for(|r| *r).await;
            running.fetch_sub(1, Ordering::SeqCst);
            Ok(CallOutput {
                content: vec![ToolResultContent::Text {
                    text: format!("done {}", ctx.tool_use_id),
                }],
                is_error: false,
                error_kind: None,
            })
        })
    }
}

struct Instant {
    name: &'static str,
    outcome: fn(&str) -> Result<CallOutput, String>,
}

impl ToolHandler for Instant {
    fn name(&self) -> &str {
        self.name
    }
    fn read_only(&self) -> bool {
        false
    }
    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let outcome = self.outcome;
        Box::pin(async move {
            if input.get("panic").is_some() {
                panic!("handler panicked on purpose");
            }
            outcome(&ctx.tool_use_id)
        })
    }
}

fn tool(handler: Arc<dyn ToolHandler>, schema: Value) -> DispatchTool {
    DispatchTool {
        handler,
        schema: Arc::new(compile(&schema).expect("schema")),
    }
}

fn object() -> Value {
    json!({"type": "object"})
}

fn call(id: &str, name: &str, input: Value) -> ToolCall {
    ToolCall {
        id: id.to_owned(),
        name: name.to_owned(),
        input,
    }
}

struct Rig {
    release: watch::Sender<bool>,
    peak: Arc<AtomicUsize>,
    started: Arc<Mutex<Vec<String>>>,
    dropped: Arc<AtomicUsize>,
    tools: Vec<DispatchTool>,
}

fn rig() -> Rig {
    let (release, receiver) = watch::channel(false);
    let running = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let started = Arc::new(Mutex::new(Vec::new()));
    let dropped = Arc::new(AtomicUsize::new(0));
    let blocking = |name, read_only| -> Arc<dyn ToolHandler> {
        Arc::new(Blocking {
            name,
            read_only,
            release: receiver.clone(),
            running: running.clone(),
            peak: peak.clone(),
            started: started.clone(),
            dropped: dropped.clone(),
        })
    };
    let ok: fn(&str) -> Result<CallOutput, String> = |id| {
        Ok(CallOutput {
            content: vec![ToolResultContent::Text {
                text: format!("ok {id}"),
            }],
            is_error: false,
            error_kind: None,
        })
    };
    let fail: fn(&str) -> Result<CallOutput, String> = |_| Err("disk full".to_owned());
    let tools = vec![
        tool(blocking("read", true), object()),
        tool(blocking("write", false), object()),
        tool(
            Arc::new(Instant {
                name: "ok",
                outcome: ok,
            }),
            object(),
        ),
        tool(
            Arc::new(Instant {
                name: "fail",
                outcome: fail,
            }),
            object(),
        ),
        tool(
            Arc::new(Instant {
                name: "typed",
                outcome: ok,
            }),
            json!({"type": "object", "required": ["n"], "properties": {"n": {"type": "integer"}}}),
        ),
    ];
    Rig {
        release,
        peak,
        started,
        dropped,
        tools,
    }
}

fn dispatcher(tools: Vec<DispatchTool>, gate: Arc<dyn PermissionGate>) -> Dispatcher {
    Dispatcher::new(tools, gate, SessionId::new_random(), "/work".into())
}

fn text(block: &oxigent_protocol::ToolResultBlock) -> String {
    block
        .content
        .iter()
        .filter_map(|c| match c {
            ToolResultContent::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn dispatch_read_only_calls_run_concurrently() {
    let rig = rig();
    let d = dispatcher(rig.tools, Arc::new(AllowAll));
    let turn = CancellationToken::new();
    let calls = vec![
        call("r1", "read", object()),
        call("r2", "read", object()),
        call("r3", "read", object()),
    ];
    let run = tokio::spawn(async move { d.dispatch(calls, &turn).await });
    tokio::time::timeout(Duration::from_secs(5), async {
        while rig.started.lock().unwrap().len() < 3 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("all three read-only calls start before any is released");
    rig.release.send_replace(true);
    let dispatched = run.await.expect("joins");
    assert_eq!(rig.peak.load(Ordering::SeqCst), 3);
    let ids: Vec<&str> = dispatched
        .results
        .iter()
        .map(|r| r.tool_use_id.as_str())
        .collect();
    assert_eq!(ids, ["r1", "r2", "r3"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn dispatch_mutating_calls_run_alone_in_call_order() {
    let rig = rig();
    let d = dispatcher(rig.tools, Arc::new(AllowAll));
    let turn = CancellationToken::new();
    let calls = vec![
        call("w1", "write", object()),
        call("r1", "read", object()),
        call("r2", "read", object()),
        call("w2", "write", object()),
    ];
    let run = tokio::spawn(async move { d.dispatch(calls, &turn).await });
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(
        *rig.started.lock().unwrap(),
        ["w1"],
        "only the first mutating call runs"
    );
    rig.release.send_replace(true);
    let dispatched = run.await.expect("joins");
    let started = rig.started.lock().unwrap().clone();
    assert_eq!(started[0], "w1");
    assert_eq!(started[3], "w2");
    assert!(
        rig.peak.load(Ordering::SeqCst) <= 2,
        "the two reads may overlap, writes never"
    );
    let ids: Vec<&str> = dispatched
        .results
        .iter()
        .map(|r| r.tool_use_id.as_str())
        .collect();
    assert_eq!(ids, ["w1", "r1", "r2", "w2"]);
    assert!(dispatched.results.iter().all(|r| !r.is_error));
}

#[tokio::test]
async fn dispatch_errors_and_panics_become_error_results_and_the_turn_goes_on() {
    let rig = rig();
    let d = dispatcher(rig.tools, Arc::new(AllowAll));
    let turn = CancellationToken::new();
    let dispatched = d
        .dispatch(
            vec![
                call("a", "fail", object()),
                call("b", "ok", json!({"panic": true})),
                call("c", "ok", object()),
                call("d", "missing", object()),
                call("e", "typed", json!({"n": "seven"})),
            ],
            &turn,
        )
        .await;
    let r = &dispatched.results;
    assert_eq!(r.len(), 5);
    assert_eq!(
        (r[0].error_kind.clone(), text(&r[0])),
        (Some(ToolErrorKind::HandlerFailed), "disk full".into())
    );
    assert_eq!(r[1].error_kind, Some(ToolErrorKind::HandlerPanicked));
    assert_eq!(text(&r[1]), "Tool ok failed unexpectedly.");
    assert!(!r[2].is_error, "the call after a panic still runs");
    assert_eq!(text(&r[2]), "ok c");
    assert_eq!(r[3].error_kind, Some(ToolErrorKind::Unavailable));
    assert_eq!(text(&r[3]), "Tool missing is not available.");
    assert_eq!(r[4].error_kind, Some(ToolErrorKind::InvalidInput));
    assert!(text(&r[4]).starts_with("Invalid input for typed: "));
    assert!(!dispatched.interrupted);
}

#[tokio::test]
async fn dispatch_cancellation_drops_the_handler_future() {
    let rig = rig();
    let d = dispatcher(rig.tools, Arc::new(AllowAll));
    let turn = CancellationToken::new();
    let trigger = turn.clone();
    let started = rig.started.clone();
    tokio::spawn(async move {
        while started.lock().unwrap().is_empty() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        trigger.cancel();
    });
    let dispatched = d
        .dispatch(
            vec![call("w1", "write", object()), call("w2", "write", object())],
            &turn,
        )
        .await;
    assert_eq!(dispatched.results.len(), 2);
    for result in &dispatched.results {
        assert_eq!(result.error_kind, Some(ToolErrorKind::Interrupted));
        assert_eq!(
            text(result),
            "The tool call was interrupted and did not complete."
        );
    }
    // The running handler's future was dropped; the second call never started.
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(rig.dropped.load(Ordering::SeqCst), 1);
    assert_eq!(*rig.started.lock().unwrap(), ["w1"]);
}

#[tokio::test]
async fn dispatch_gate_denials_and_updated_input() {
    let rig = rig();
    let calls_seen = Arc::new(AtomicUsize::new(0));
    let seen = calls_seen.clone();
    let callback: GateCallback = Arc::new(move |request: CallbackRequest| {
        seen.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            Ok(match request.call.tool_use_id.as_str() {
                "deny" => CallbackDecision::Deny {
                    message: "not today".into(),
                    interrupt: false,
                },
                "fix" => CallbackDecision::Allow {
                    updated_input: Some(json!({"n": 3})),
                    updates: Vec::new(),
                },
                "break" => CallbackDecision::Allow {
                    updated_input: Some(json!({"n": "x"})),
                    updates: Vec::new(),
                },
                "stop" => CallbackDecision::Deny {
                    message: "stop it".into(),
                    interrupt: true,
                },
                _ => CallbackDecision::Allow {
                    updated_input: None,
                    updates: Vec::new(),
                },
            })
        })
    });
    let d = dispatcher(rig.tools, Arc::new(engine(Some(callback))));
    let turn = CancellationToken::new();
    let dispatched = d
        .dispatch(
            vec![
                call("deny", "ok", object()),
                call("fix", "typed", json!({"n": "bad"})),
                call("break", "typed", json!({"n": 1})),
                call("stop", "ok", object()),
                call("after", "ok", object()),
            ],
            &turn,
        )
        .await;
    let r = &dispatched.results;
    assert_eq!(r[0].error_kind, Some(ToolErrorKind::PermissionDenied));
    assert_eq!(text(&r[0]), "Permission denied: not today");
    // The original input fails the schema before the gate is asked.
    assert_eq!(r[1].error_kind, Some(ToolErrorKind::InvalidInput));
    assert_eq!(
        r[2].error_kind,
        Some(ToolErrorKind::InvalidInput),
        "an updated input is validated"
    );
    assert_eq!(r[3].error_kind, Some(ToolErrorKind::PermissionDenied));
    assert_eq!(
        r[4].error_kind,
        Some(ToolErrorKind::Interrupted),
        "calls after a deny with interrupt are not run"
    );
    assert!(dispatched.interrupted);
    assert!(turn.is_cancelled());
    assert_eq!(
        calls_seen.load(Ordering::SeqCst),
        3,
        "deny, break, stop reach the gate"
    );

    let no_handler = dispatcher(rig_tools_only(), Arc::new(engine(None)));
    let denied = no_handler
        .dispatch(vec![call("x", "ok", object())], &CancellationToken::new())
        .await;
    assert_eq!(
        denied.results[0].error_kind,
        Some(ToolErrorKind::PermissionDenied)
    );
}

/// The permission engine with no rule: a test tool reaches the ask outcome, so the callback
/// decides, and without one the call is denied (what the interim gate of C001-T-022 did).
fn engine(callback: Option<GateCallback>) -> PermissionEngine {
    let cwd = std::env::temp_dir();
    PermissionEngine::new(EngineConfig {
        rules: RuleSet::new(),
        dirs: WorkingDirs::new(DirForms::of(&cwd, &cwd)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(
            oxigent_protocol::PermissionMode::Default,
            false,
        )),
        cwd,
        home: None,
        shell_home: None,
        callback,
        diagnostics: oxigent_core::diagnostics::Diagnostics::disabled(),
    })
}

fn rig_tools_only() -> Vec<DispatchTool> {
    rig().tools
}

#[tokio::test]
async fn dispatch_a_panicking_handler_never_aborts_the_caller() {
    let flag = Arc::new(AtomicBool::new(false));
    let rig = rig();
    let d = dispatcher(rig.tools, Arc::new(AllowAll));
    let task = tokio::spawn({
        let flag = flag.clone();
        async move {
            let out = d
                .dispatch(
                    vec![call("p", "ok", json!({"panic": 1}))],
                    &CancellationToken::new(),
                )
                .await;
            flag.store(true, Ordering::SeqCst);
            out
        }
    });
    let out = task.await.expect("the calling task did not panic");
    assert!(flag.load(Ordering::SeqCst));
    assert_eq!(
        out.results[0].error_kind,
        Some(ToolErrorKind::HandlerPanicked)
    );
}

// -------------------------------------------------------------------------------------------
// C001-T-113 extension of C001-TC-020: the scenarios as written, asserting request 2 and the
// result message through the session task and the mocked model client.
// -------------------------------------------------------------------------------------------

mod common;

use common::{Behavior, Fixture};
use oxigent_core::session::start_query;
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_protocol::{Message, ResultSubtype, TerminalReason};

async fn run_session(
    fixtures: &[Fixture],
    responses: Vec<Turn>,
    text: &str,
) -> (MockModelClient, Vec<Message>) {
    let mock = MockModelClient::new();
    for r in responses {
        mock.push(r);
    }
    let spec = common::spec_fixtures(fixtures);
    let messages = common::collect(start_query(
        spec,
        Arc::new(mock.clone()),
        common::prompt(text),
    ))
    .await;
    (mock, messages)
}

fn lookup(order: &str) -> Value {
    common::call("toolu_01", "lookup_order", json!({"order_id": order}))
}

fn two_responses(first: &[Value], last_text: &str) -> Vec<Turn> {
    vec![
        common::response("m1", first, "tool_use"),
        common::response("m2", &[common::text(last_text)], "end_turn"),
    ]
}

#[tokio::test]
async fn ts_03010_valid_and_allowed() {
    let f = Fixture::lookup_order(Behavior::Lookup);
    let (mock, _) = run_session(
        std::slice::from_ref(&f),
        two_responses(&[lookup("7")], "ok"),
        "Find order 7",
    )
    .await;
    assert_eq!(f.run_count(), 1);
    assert_eq!(
        common::result_text(&common::results_of_request(&mock, 1)[0]),
        "Order 7"
    );
}

#[tokio::test]
async fn ts_03014_text_image_text() {
    let f = Fixture::lookup_order(Behavior::Content(
        vec![
            ToolResultContent::Text {
                text: "Order 7".into(),
            },
            ToolResultContent::Image {
                source: oxigent_protocol::ImageSource::new("image/png", "iVBORw0KGgoAAAAN"),
            },
            ToolResultContent::Text { text: "end".into() },
        ],
        false,
    ));
    let (mock, _) = run_session(
        std::slice::from_ref(&f),
        two_responses(&[lookup("7")], "ok"),
        "Find order 7",
    )
    .await;
    let result = &common::results_of_request(&mock, 1)[0];
    assert_eq!(result["is_error"], false);
    assert_eq!(
        result["content"],
        json!([
            {"type": "text", "text": "Order 7"},
            {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "iVBORw0KGgoAAAAN"}},
            {"type": "text", "text": "end"}
        ])
    );
}

#[tokio::test]
async fn ts_03015_a_result_marked_as_an_error() {
    let f = Fixture::lookup_order(Behavior::Content(
        vec![ToolResultContent::Text {
            text: "Order not found".into(),
        }],
        true,
    ));
    let (mock, _) = run_session(
        std::slice::from_ref(&f),
        two_responses(&[lookup("999")], "ok"),
        "Find order 999",
    )
    .await;
    let result = &common::results_of_request(&mock, 1)[0];
    assert_eq!(common::result_text(result), "Order not found");
    assert_eq!(result["is_error"], true);
}

#[tokio::test]
async fn ts_03016_handler_returns_an_error() {
    let f = Fixture::lookup_order(Behavior::Error("database unavailable"));
    let (mock, messages) = run_session(
        std::slice::from_ref(&f),
        two_responses(&[lookup("7")], "ok"),
        "Find order 7",
    )
    .await;
    let result = &common::results_of_request(&mock, 1)[0];
    assert_eq!(result["is_error"], true);
    assert_eq!(common::result_text(result), "database unavailable");
    assert_eq!(common::result_of(&messages).subtype, ResultSubtype::Success);
}

#[tokio::test]
async fn ts_03017_handler_panics() {
    let f = Fixture::lookup_order(Behavior::Panic("boom"));
    let (mock, messages) = run_session(
        std::slice::from_ref(&f),
        two_responses(&[lookup("7")], "ok"),
        "Find order 7",
    )
    .await;
    let result = &common::results_of_request(&mock, 1)[0];
    assert_eq!(result["is_error"], true);
    assert_eq!(
        common::result_text(result),
        "Tool lookup_order failed unexpectedly."
    );
    assert_eq!(common::result_of(&messages).subtype, ResultSubtype::Success);
}

#[tokio::test(start_paused = true)]
async fn ts_03018_a_panic_does_not_disturb_a_concurrent_call() {
    let boom = Fixture::with(
        "ro_boom",
        true,
        json!({"type": "object"}),
        Behavior::Panic("boom"),
    );
    let sleep = Fixture::sleeper("ro_sleep", true);
    let calls = [
        common::call("b", "ro_boom", json!({})),
        common::call("s", "ro_sleep", json!({"ms": 100})),
    ];
    let (mock, _) = run_session(&[boom, sleep], two_responses(&calls, "ok"), "Run both").await;
    let results = common::results_of_request(&mock, 1);
    assert_eq!(results[0]["is_error"], true);
    assert_eq!(results[1]["is_error"], false);
    assert_eq!(common::result_text(&results[1]), "slept s");
}

#[tokio::test]
async fn ts_03022_the_model_sees_the_error_and_finishes() {
    let f = Fixture::lookup_order(Behavior::Error("nope"));
    let (mock, messages) = run_session(
        std::slice::from_ref(&f),
        two_responses(&[lookup("7")], "Sorry"),
        "Find order 7",
    )
    .await;
    assert_eq!(mock.requests().len(), 2);
    let result = common::result_of(&messages);
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
    assert_eq!(result.result.as_deref(), Some("Sorry"));
}

#[tokio::test]
async fn ts_03023_three_failing_calls_in_one_response() {
    let f = Fixture::lookup_order(Behavior::Error("down"));
    let calls: Vec<Value> = ["a", "b", "c"]
        .iter()
        .map(|id| common::call(id, "lookup_order", json!({"order_id": "1"})))
        .collect();
    let (mock, messages) = run_session(
        std::slice::from_ref(&f),
        two_responses(&calls, "ok"),
        "Find three orders",
    )
    .await;
    let results = common::results_of_request(&mock, 1);
    assert_eq!(results.len(), 3);
    assert!(results.iter().all(|r| r["is_error"] == true));
    assert_eq!(common::result_of(&messages).subtype, ResultSubtype::Success);
}

type Interval = (tokio::time::Instant, tokio::time::Instant);

fn overlap(a: Interval, b: Interval) -> bool {
    a.0 < b.1 && b.0 < a.1
}

#[tokio::test(start_paused = true)]
async fn ts_03032_mixed_response_of_five_calls() {
    let ro = Fixture::sleeper("ro_sleep", true);
    let rw = Fixture::sleeper("rw_sleep", false);
    let input = json!({"ms": 200});
    let calls = [
        common::call("A", "ro_sleep", input.clone()),
        common::call("B", "ro_sleep", input.clone()),
        common::call("C", "rw_sleep", input.clone()),
        common::call("D", "ro_sleep", input.clone()),
        common::call("E", "ro_sleep", input),
    ];
    let _ = run_session(
        &[ro.clone(), rw.clone()],
        two_responses(&calls, "ok"),
        "Run five",
    )
    .await;
    let (a, b, c) = (ro.interval("A"), ro.interval("B"), rw.interval("C"));
    let (d, e) = (ro.interval("D"), ro.interval("E"));
    assert!(overlap(a, b));
    assert!(
        c.0 >= a.1 && c.0 >= b.1,
        "C starts after A and B have ended"
    );
    assert!(d.0 >= c.1 && e.0 >= c.1, "D and E start after C has ended");
    assert!(overlap(d, e));
}

#[tokio::test(start_paused = true)]
async fn ts_03033_two_consecutive_mutating_calls_never_overlap() {
    let rw = Fixture::sleeper("rw_sleep", false);
    let input = json!({"ms": 200});
    let calls = [
        common::call("1", "rw_sleep", input.clone()),
        common::call("2", "rw_sleep", input),
    ];
    let _ = run_session(
        std::slice::from_ref(&rw),
        two_responses(&calls, "ok"),
        "Run two",
    )
    .await;
    assert!(rw.interval("2").0 >= rw.interval("1").1);
}

#[tokio::test(start_paused = true)]
async fn ts_03036_two_calls_of_a_custom_tool_by_declaration() {
    for (name, read_only, overlapping) in [("ro_sleep", true, true), ("rw_sleep", false, false)] {
        let tool = Fixture::sleeper(name, read_only);
        let input = json!({"ms": 200});
        let calls = [
            common::call("1", name, input.clone()),
            common::call("2", name, input),
        ];
        let _ = run_session(
            std::slice::from_ref(&tool),
            two_responses(&calls, "ok"),
            "Run two",
        )
        .await;
        assert_eq!(
            overlap(tool.interval("1"), tool.interval("2")),
            overlapping,
            "{name}"
        );
    }
}

/// C001-TS-01008 and C001-TS-03011 at dispatcher level (C001-T-043): a bare deny rule on the tool
/// refuses the call before its handler runs; the call gets an error result and is reported as a
/// denial with its name, ID, input and reason.
#[tokio::test]
async fn dispatch_a_call_denied_by_a_rule_is_not_run_ts_01008_ts_03011() {
    let cwd = std::env::temp_dir();
    let mut rules = RuleSet::new();
    rules
        .add_text(
            oxigent_core::permission::rules::Layer::Options,
            oxigent_protocol::RuleBehavior::Deny,
            "ok",
            &oxigent_core::diagnostics::Diagnostics::disabled(),
        )
        .unwrap();
    let gate = PermissionEngine::new(EngineConfig {
        rules,
        dirs: WorkingDirs::new(DirForms::of(&cwd, &cwd)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(
            oxigent_protocol::PermissionMode::Default,
            false,
        )),
        cwd,
        home: None,
        shell_home: None,
        callback: None,
        diagnostics: oxigent_core::diagnostics::Diagnostics::disabled(),
    });
    let d = dispatcher(rig_tools_only(), Arc::new(gate));
    let dispatched = d
        .dispatch(
            vec![call("toolu_04", "ok", json!({"order_id": "7"}))],
            &CancellationToken::new(),
        )
        .await;
    let result = &dispatched.results[0];
    assert_eq!(result.error_kind, Some(ToolErrorKind::PermissionDenied));
    assert!(
        text(result).contains("denied by the rule ok"),
        "{}",
        text(result)
    );
    assert!(!text(result).starts_with("ok "), "the handler did not run");
    assert_eq!(dispatched.denials.len(), 1);
    assert_eq!(dispatched.denials[0].tool_name, "ok");
    assert_eq!(dispatched.denials[0].tool_use_id, "toolu_04");
    assert_eq!(dispatched.denials[0].tool_input, json!({"order_id": "7"}));
}
