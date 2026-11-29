//! Module-level part of C001-TC-020 (C001-T-022): the dispatcher called directly with test-tool
//! calls. Read-only calls run concurrently, mutating calls one at a time in call order; one
//! result per call in call order; handler errors and panics become error results; a cancelled
//! handler's future is dropped. The handlers here are runtime-level twins of the C001-T-021
//! doubles (the public-trait doubles need the facade, which C001-T-113 drives).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use oxigent_core::permission::gate::{
    AllowAll, GateCallback, GateDecision, InterimGate, PermissionGate,
};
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
    let callback: GateCallback = Arc::new(move |request| {
        seen.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            Ok(match request.tool_use_id.as_str() {
                "deny" => GateDecision::Deny {
                    message: "not today".into(),
                    interrupt: false,
                },
                "fix" => GateDecision::Allow {
                    updated_input: Some(json!({"n": 3})),
                },
                "break" => GateDecision::Allow {
                    updated_input: Some(json!({"n": "x"})),
                },
                "stop" => GateDecision::Deny {
                    message: "stop it".into(),
                    interrupt: true,
                },
                _ => GateDecision::Allow {
                    updated_input: None,
                },
            })
        })
    });
    let d = dispatcher(rig.tools, Arc::new(InterimGate::new(Some(callback))));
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

    let no_handler = dispatcher(rig_tools_only(), Arc::new(InterimGate::new(None)));
    let denied = no_handler
        .dispatch(vec![call("x", "ok", object())], &CancellationToken::new())
        .await;
    assert_eq!(
        denied.results[0].error_kind,
        Some(ToolErrorKind::PermissionDenied)
    );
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
