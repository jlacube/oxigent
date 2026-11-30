//! C001-TC-028 (C001-T-030): interrupt, cancel, close and drop (C001-IF-001 §14, C001-REQ-0137 to
//! C001-REQ-0143, C001-REQ-0154) against the mock Messages API server, with a delayed tool and
//! responses that stream a little and then stall for 60 s. C001-TS-01070 to C001-TS-01085,
//! C001-TS-01107, C001-TS-01108. Also run here:
//! - the interrupt and cancel rows of C001-TS-01047;
//! - C001-TS-01050;
//! - the interrupt rows of C001-TS-01054 and the `aborted_tools` row of C001-TS-01056;
//! - C001-TS-03024 (extension of C001-TC-019);
//! - C001-TS-01026, moved here from C001-T-028 by D-004.
//!
//! Every wait on an interrupt or cancel is bounded by 1 s.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/tests/support/mod.rs"]
mod support;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures_util::{FutureExt, StreamExt};
use oxigent::{
    Client, Error, Message, MessageStream, OptionsBuilder, ResultMessage, ResultSubtype,
    TerminalReason, ToolError, ToolOutput, query, tool,
};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::{Value, json};
use support::{against, text_response, tool_call, tool_calls};
use tokio::sync::Notify;

const BOUND: Duration = Duration::from_secs(1);
const STALL: Duration = Duration::from_secs(60);

// --- Tools -------------------------------------------------------------------------------------

/// What the test tools observed.
#[derive(Clone, Default)]
struct Probe {
    started: Arc<Notify>,
    cancelled: Arc<AtomicBool>,
    cancelled_at: Arc<Mutex<Option<Instant>>>,
    notes: Arc<AtomicUsize>,
    /// "cancelled" when the handler's cancelled() future completed, "dropped" when its future
    /// was dropped (C001-TS-03024).
    events: Arc<Mutex<Vec<&'static str>>>,
}

struct DropGuard(Arc<Mutex<Vec<&'static str>>>);

impl Drop for DropGuard {
    fn drop(&mut self) {
        self.0.lock().unwrap().push("dropped");
    }
}

/// `slow_echo` (waits `wait_ms`, watching its cancellation), `write_note` (counts its runs),
/// `echo`, and `ro_sleep` (read-only, holds a drop guard), all allowed.
fn with_tools(builder: OptionsBuilder, probe: &Probe) -> OptionsBuilder {
    let schema = json!({"type": "object", "properties": {"text": {"type": "string"},
        "wait_ms": {"type": "integer"}}});
    let slow = {
        let probe = probe.clone();
        tool(
            "slow_echo",
            "Echo after a delay",
            schema.clone(),
            move |input: Value, ctx| {
                let probe = probe.clone();
                async move {
                    probe.started.notify_one();
                    let wait = Duration::from_millis(input["wait_ms"].as_u64().unwrap_or(0));
                    tokio::select! {
                        () = ctx.cancelled() => {
                            probe.cancelled.store(true, Ordering::SeqCst);
                            *probe.cancelled_at.lock().unwrap() = Some(Instant::now());
                            Err(ToolError::new("cancelled"))
                        }
                        () = tokio::time::sleep(wait) => Ok(ToolOutput::text(input["text"].as_str().unwrap_or("done"))),
                    }
                }
            },
        )
    };
    let note = {
        let probe = probe.clone();
        tool("write_note", "Write a note", schema.clone(), move |_, _| {
            probe.notes.fetch_add(1, Ordering::SeqCst);
            async { Ok(ToolOutput::text("noted")) }
        })
    };
    let echo = tool(
        "echo",
        "Echo",
        schema.clone(),
        |input: Value, _| async move {
            Ok(ToolOutput::text(input["text"].as_str().unwrap_or_default()))
        },
    );
    let ro_sleep = {
        let probe = probe.clone();
        tool(
            "ro_sleep",
            "Sleep, read-only",
            schema,
            move |input: Value, ctx| {
                let probe = probe.clone();
                async move {
                    let _guard = DropGuard(Arc::clone(&probe.events));
                    probe.started.notify_one();
                    let wait = Duration::from_millis(input["wait_ms"].as_u64().unwrap_or(0));
                    tokio::select! {
                        () = ctx.cancelled() => {
                            probe.events.lock().unwrap().push("cancelled");
                            *probe.cancelled_at.lock().unwrap() = Some(Instant::now());
                            Err(ToolError::new("cancelled"))
                        }
                        () = tokio::time::sleep(wait) => Ok(ToolOutput::text("slept")),
                    }
                }
            },
        )
        .read_only(true)
    };
    builder
        .custom_tool(slow)
        .custom_tool(note)
        .custom_tool(echo)
        .custom_tool(ro_sleep)
        .allowed_tools(["slow_echo", "write_note", "echo", "ro_sleep"])
}

// --- Scripts -----------------------------------------------------------------------------------

/// A `slow_echo` call waiting 60 s.
fn slow_call(id: &str, tool_use_id: &str) -> Response {
    Response::sse(&tool_call(
        id,
        tool_use_id,
        "slow_echo",
        &json!({"text": "A", "wait_ms": 60_000}),
    ))
}

/// A text response that streams message_start, content_block_start and one delta, then stalls.
fn stalled_text() -> Response {
    Response::sse(&text_response("msg_s", "Answer")).pause_after(3, STALL)
}

fn ok(id: &str) -> Response {
    Response::sse(&text_response(id, "Ok"))
}

// --- Session helpers ---------------------------------------------------------------------------

async fn open(api: &MockApi, probe: &Probe, partial: bool) -> (Client, MessageStream) {
    let options = with_tools(against(&api.base_url(), "interrupt"), probe)
        .include_partial_messages(partial)
        .build()
        .unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    let init = next(&mut stream).await;
    assert!(matches!(
        init,
        Message::System(oxigent::SystemMessage::Init(_))
    ));
    (client, stream)
}

async fn next_item(stream: &mut MessageStream) -> Option<Result<Message, Error>> {
    tokio::time::timeout(Duration::from_secs(10), stream.next())
        .await
        .expect("an item in time")
}

async fn next(stream: &mut MessageStream) -> Message {
    next_item(stream).await.expect("open").expect("ok")
}

async fn next_result(stream: &mut MessageStream) -> ResultMessage {
    loop {
        if let Message::Result(result) = next(stream).await {
            return result;
        }
    }
}

/// Reads until a stream-event message carrying a content_block_delta.
async fn until_delta(stream: &mut MessageStream) {
    loop {
        if let Message::StreamEvent(event) = next(stream).await
            && event.event["type"] == "content_block_delta"
        {
            return;
        }
    }
}

/// Every item until the stream ends.
async fn rest(stream: &mut MessageStream) -> Vec<Result<Message, Error>> {
    let mut items = Vec::new();
    while let Some(item) = next_item(stream).await {
        items.push(item);
    }
    items
}

/// Whether the stream yields nothing within 200 ms.
async fn quiet(stream: &mut MessageStream) -> bool {
    tokio::time::timeout(Duration::from_millis(200), stream.next())
        .await
        .is_err()
}

async fn wait_dropped(api: &MockApi, index: usize) {
    tokio::time::timeout(BOUND, async {
        while !api.dropped().contains(&index) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the request was dropped within 1 s");
}

async fn wait_flag(flag: &AtomicBool) {
    tokio::time::timeout(BOUND, async {
        while !flag.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the handler observed cancellation within 1 s");
}

fn results_of(items: &[Result<Message, Error>]) -> usize {
    items
        .iter()
        .filter(|i| matches!(i, Ok(Message::Result(_))))
        .count()
}

fn last_user_texts(request: &RecordedRequest) -> Vec<String> {
    let last = request.body["messages"].as_array().unwrap().last().unwrap();
    last["content"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| b["type"] == "text")
        .map(|b| b["text"].as_str().unwrap().to_owned())
        .collect()
}

/// Every tool_result block of a request, by tool_use_id: (is_error, text).
fn tool_results(request: &RecordedRequest) -> Vec<(String, bool, String)> {
    let mut found = Vec::new();
    for message in request.body["messages"].as_array().unwrap() {
        if let Some(blocks) = message["content"].as_array() {
            for block in blocks.iter().filter(|b| b["type"] == "tool_result") {
                let text = block["content"]
                    .as_array()
                    .map(|c| {
                        c.iter()
                            .filter_map(|p| p["text"].as_str())
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
                    .unwrap_or_default();
                found.push((
                    block["tool_use_id"].as_str().unwrap().to_owned(),
                    block["is_error"].as_bool().unwrap_or(false),
                    text,
                ));
            }
        }
    }
    found
}

// --- Interrupt ---------------------------------------------------------------------------------

#[tokio::test]
async fn ts_01070_and_01054_interrupt_while_a_response_streams() {
    let api = MockApi::start().await.unwrap();
    api.push(stalled_text());
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, true).await;
    client.send("Go").await.unwrap();
    until_delta(&mut stream).await;
    tokio::time::timeout(BOUND, client.interrupt())
        .await
        .expect("interrupt within 1 s")
        .unwrap();
    let result = next_result(&mut stream).await;
    assert_eq!(result.subtype, ResultSubtype::ErrorDuringExecution);
    assert_eq!(
        result.terminal_reason,
        Some(TerminalReason::AbortedStreaming)
    );
    wait_dropped(&api, 0).await;
}

#[tokio::test]
async fn ts_01071_01054_and_01056_interrupt_while_a_tool_call_runs() {
    let api = MockApi::start().await.unwrap();
    api.push(slow_call("msg_1", "toolu_A"));
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, false).await;
    client.send("Go").await.unwrap();
    probe.started.notified().await;
    tokio::time::timeout(BOUND, client.interrupt())
        .await
        .expect("interrupt within 1 s")
        .unwrap();
    wait_flag(&probe.cancelled).await;
    let result = next_result(&mut stream).await;
    assert_eq!(result.subtype, ResultSubtype::ErrorDuringExecution);
    assert_eq!(result.terminal_reason, Some(TerminalReason::AbortedTools));
    // C001-TS-01056, the aborted_tools row.
    assert!(result.is_error);
}

#[tokio::test]
async fn ts_01072_two_simultaneous_interrupts_end_the_turn_once() {
    let api = MockApi::start().await.unwrap();
    api.push(slow_call("msg_1", "toolu_A"));
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, false).await;
    client.send("Go").await.unwrap();
    probe.started.notified().await;
    let other = client.clone();
    let (a, b) = tokio::join!(client.interrupt(), other.interrupt());
    a.unwrap();
    b.unwrap();
    client.close().await.unwrap();
    assert_eq!(results_of(&rest(&mut stream).await), 1);
}

#[tokio::test]
async fn ts_01073_interrupted_calls_are_closed_before_the_next_request() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_calls(
        "msg_1",
        &[
            (
                "toolu_A",
                "slow_echo",
                json!({"text": "A", "wait_ms": 60_000}),
            ),
            ("toolu_B", "write_note", json!({"text": "B"})),
        ],
        "tool_use",
    )));
    api.push(ok("msg_2"));
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, false).await;
    client.send("Go").await.unwrap();
    probe.started.notified().await;
    client.interrupt().await.unwrap();
    next_result(&mut stream).await;
    client.send("Continue").await.unwrap();
    next_result(&mut stream).await;
    let results = tool_results(&api.requests()[1]);
    for id in ["toolu_A", "toolu_B"] {
        let (_, is_error, text) = results
            .iter()
            .find(|(i, _, _)| i == id)
            .unwrap_or_else(|| panic!("a result for {id}: {results:?}"));
        assert!(is_error, "{id}");
        assert!(text.contains("interrupted"), "{id}: {text}");
    }
    assert_eq!(
        probe.notes.load(Ordering::SeqCst),
        0,
        "write_note never ran"
    );
}

/// A row of C001-TS-01074: the first response, the options it needs, the words of the reason.
type Row = (
    Response,
    Box<dyn Fn(OptionsBuilder) -> OptionsBuilder>,
    Vec<&'static str>,
);

#[tokio::test]
async fn ts_01074_a_call_left_open_is_closed_with_its_reason() {
    let call = || tool_call("msg_1", "toolu_X", "echo", &json!({"text": "x"}));
    let rows: Vec<Row> = vec![
        (
            Response::sse(&call().replace(
                "\"stop_reason\":\"tool_use\"",
                "\"stop_reason\":\"max_tokens\"",
            )),
            Box::new(|b| b),
            vec!["truncated response"],
        ),
        (
            Response::sse(&call()),
            Box::new(|b| b.max_turns(1)),
            vec!["max-turns limit"],
        ),
        (
            // 3000 input tokens on claude-opus-5-5: 0.012 USD, plus the output tokens.
            Response::sse(&call().replace("\"input_tokens\":10", "\"input_tokens\":3000")),
            Box::new(|b| b.max_budget_usd(0.01)),
            vec!["budget", "exhausted"],
        ),
    ];
    for (first, configure, words) in rows {
        let api = MockApi::start().await.unwrap();
        api.push(first);
        api.push(ok("msg_2"));
        let probe = Probe::default();
        let options = configure(with_tools(against(&api.base_url(), "01074"), &probe))
            .build()
            .unwrap();
        let (client, mut stream) = Client::connect(options).await.unwrap();
        client.send("Go").await.unwrap();
        // The synthetic result closing toolu_X is on the stream as a synthetic user message.
        let mut synthetic = String::new();
        loop {
            match next(&mut stream).await {
                Message::User(user) if user.is_synthetic => synthetic = format!("{user:?}"),
                Message::Result(_) => break,
                _ => {}
            }
        }
        for word in &words {
            assert!(synthetic.contains(word), "{synthetic}");
        }
        client.send("Continue").await.unwrap();
        let second = next_result(&mut stream).await;
        if words == ["budget", "exhausted"] {
            // D-005: C001-TS-01065 refuses turn 2 without a request once the budget is spent, so
            // the "next request" of this row is never sent; the synthetic result was checked on
            // the stream above.
            assert_eq!(
                second.terminal_reason,
                Some(TerminalReason::BudgetExhausted)
            );
            assert_eq!(api.requests().len(), 1);
            continue;
        }
        let results = tool_results(&api.requests()[1]);
        let (_, is_error, text) = results
            .iter()
            .find(|(i, _, _)| i == "toolu_X")
            .unwrap_or_else(|| panic!("a result for toolu_X: {results:?}"));
        assert!(is_error);
        for word in words {
            assert!(text.contains(word), "{text}");
        }
    }
}

#[tokio::test]
async fn ts_01075_and_01076_interrupts_between_turns_are_no_ops() {
    let api = MockApi::start().await.unwrap();
    api.push(ok("msg_1"));
    api.push(ok("msg_2"));
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, false).await;
    client.send("First").await.unwrap();
    next_result(&mut stream).await;
    for _ in 0..3 {
        client.interrupt().await.unwrap();
    }
    assert!(quiet(&mut stream).await, "no message");
    client.send("Second").await.unwrap();
    next_result(&mut stream).await;
    let requests = api.requests();
    let one = requests[0].body["messages"].as_array().unwrap().len();
    let two = requests[1].body["messages"].as_array().unwrap();
    assert_eq!(
        two.len(),
        one + 2,
        "the history plus the answer and the new message"
    );
    assert_eq!(last_user_texts(&requests[1]), ["Second"]);
}

#[tokio::test]
async fn ts_01026_a_message_queued_before_an_interrupt_is_sent_afterwards() {
    let api = MockApi::start().await.unwrap();
    api.push(slow_call("msg_1", "toolu_A"));
    api.push(ok("msg_2"));
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, false).await;
    client.send("Go").await.unwrap();
    probe.started.notified().await;
    client.send("After interrupt").await.unwrap();
    client.interrupt().await.unwrap();
    let interrupted = next_result(&mut stream).await;
    assert_eq!(
        interrupted.terminal_reason,
        Some(TerminalReason::AbortedTools)
    );
    let next_turn = next_result(&mut stream).await;
    assert_eq!(next_turn.subtype, ResultSubtype::Success);
    assert_eq!(last_user_texts(&api.requests()[1]), ["After interrupt"]);
}

// --- Cancel ------------------------------------------------------------------------------------

#[tokio::test]
async fn ts_01077_and_01047_cancel_a_query_while_a_response_streams() {
    let api = MockApi::start().await.unwrap();
    api.push(stalled_text());
    let options = against(&api.base_url(), "01077")
        .include_partial_messages(true)
        .build()
        .unwrap();
    let mut q = query("Go", options);
    let handle = q.cancel_handle();
    loop {
        let item = q.next().await.expect("open").expect("ok");
        if let Message::StreamEvent(event) = &item
            && event.event["type"] == "content_block_delta"
        {
            break;
        }
    }
    handle.cancel();
    let items: Vec<_> = tokio::time::timeout(BOUND, q.collect::<Vec<_>>())
        .await
        .expect("the stream ends within 1 s");
    // C001-TS-01047, the cancel row: message_stop first.
    match items.first() {
        Some(Ok(Message::StreamEvent(event))) => assert_eq!(event.event["type"], "message_stop"),
        other => panic!("message_stop first: {other:?}"),
    }
    assert!(matches!(items.last(), Some(Err(Error::Cancelled))));
    assert_eq!(results_of(&items), 0);
    wait_dropped(&api, 0).await;
}

#[tokio::test]
async fn ts_01047_an_interrupt_closes_the_cut_stream_with_message_stop() {
    let api = MockApi::start().await.unwrap();
    api.push(stalled_text());
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, true).await;
    client.send("Go").await.unwrap();
    until_delta(&mut stream).await;
    let interrupt = tokio::spawn({
        let client = client.clone();
        async move { client.interrupt().await }
    });
    match next(&mut stream).await {
        Message::StreamEvent(event) => assert_eq!(event.event["type"], "message_stop"),
        other => panic!("message_stop next: {other:?}"),
    }
    interrupt.await.unwrap().unwrap();
}

#[tokio::test]
async fn ts_01078_cancel_a_client_session_while_a_tool_call_runs() {
    let api = MockApi::start().await.unwrap();
    api.push(slow_call("msg_1", "toolu_A"));
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, false).await;
    client.send("Go").await.unwrap();
    probe.started.notified().await;
    client.cancel();
    wait_flag(&probe.cancelled).await;
    let items = tokio::time::timeout(BOUND, rest(&mut stream))
        .await
        .expect("the stream ends within 1 s");
    assert!(
        matches!(items.last(), Some(Err(Error::Cancelled))),
        "{items:?}"
    );
    assert_eq!(results_of(&items), 0);
}

#[tokio::test]
async fn ts_01079_cancelling_twice_yields_one_cancellation_error() {
    let api = MockApi::start().await.unwrap();
    api.push(stalled_text());
    let options = against(&api.base_url(), "01079")
        .include_partial_messages(true)
        .build()
        .unwrap();
    let mut q = query("Go", options);
    loop {
        if let Message::StreamEvent(event) = q.next().await.expect("open").expect("ok")
            && event.event["type"] == "content_block_delta"
        {
            break;
        }
    }
    let (one, two) = (q.cancel_handle(), q.cancel_handle());
    let (a, b) = tokio::join!(
        tokio::spawn(async move { one.cancel() }),
        tokio::spawn(async move { two.cancel() })
    );
    a.unwrap();
    b.unwrap();
    let items: Vec<_> = tokio::time::timeout(BOUND, q.collect::<Vec<_>>())
        .await
        .expect("ends");
    let errors = items
        .iter()
        .filter(|i| matches!(i, Err(Error::Cancelled)))
        .count();
    assert_eq!(errors, 1);
    assert!(matches!(items.last(), Some(Err(Error::Cancelled))));
}

#[tokio::test]
async fn ts_01050_a_cancelled_turn_yields_no_result_message() {
    let api = MockApi::start().await.unwrap();
    api.push(slow_call("msg_1", "toolu_A"));
    let probe = Probe::default();
    let options = with_tools(against(&api.base_url(), "01050"), &probe)
        .build()
        .unwrap();
    let mut q = query("Go", options);
    let handle = q.cancel_handle();
    let started = probe.started.clone();
    let canceller = tokio::spawn(async move {
        started.notified().await;
        handle.cancel();
    });
    let items: Vec<_> = tokio::time::timeout(Duration::from_secs(10), (&mut q).collect::<Vec<_>>())
        .await
        .expect("ends");
    canceller.await.unwrap();
    assert_eq!(results_of(&items), 0);
    assert!(matches!(items.last(), Some(Err(Error::Cancelled))));
}

// --- Drop --------------------------------------------------------------------------------------

#[tokio::test]
async fn ts_01080_dropping_the_stream_during_a_tool_call() {
    let api = MockApi::start().await.unwrap();
    api.push(slow_call("msg_1", "toolu_A"));
    let probe = Probe::default();
    let options = with_tools(against(&api.base_url(), "01080"), &probe)
        .build()
        .unwrap();
    let mut q = query("Go", options);
    let started = probe.started.clone();
    let poller = tokio::spawn(async move {
        tokio::select! {
            () = started.notified() => {}
            _ = (&mut q).collect::<Vec<_>>() => panic!("the query ended early"),
        }
        drop(q);
    });
    poller.await.unwrap();
    wait_flag(&probe.cancelled).await;
}

#[tokio::test]
async fn ts_01081_dropping_the_client_during_a_streamed_response() {
    let api = MockApi::start().await.unwrap();
    api.push(stalled_text());
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, true).await;
    client.send("Go").await.unwrap();
    until_delta(&mut stream).await;
    drop(client);
    wait_dropped(&api, 0).await;
}

// --- Close -------------------------------------------------------------------------------------

#[tokio::test]
async fn ts_01082_close_during_a_running_turn() {
    let api = MockApi::start().await.unwrap();
    api.push(slow_call("msg_1", "toolu_A"));
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, false).await;
    client.send("Go").await.unwrap();
    probe.started.notified().await;
    tokio::time::timeout(BOUND, client.close())
        .await
        .expect("close within 1 s")
        .unwrap();
    // Close completed only once the result was in the stream: it is there at once.
    let mut result = None;
    while let Some(item) = stream.next().now_or_never().flatten() {
        if let Ok(Message::Result(r)) = item {
            result = Some(r);
            break;
        }
    }
    let result = result.expect("the result was already in the stream when close completed");
    assert_eq!(result.terminal_reason, Some(TerminalReason::AbortedTools));
    assert!(
        next_item(&mut stream).await.is_none(),
        "the stream ends after the result"
    );
}

#[tokio::test]
async fn ts_01083_close_discards_queued_messages() {
    let api = MockApi::start().await.unwrap();
    api.push(slow_call("msg_1", "toolu_A"));
    api.push(ok("msg_2"));
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, false).await;
    client.send("Go").await.unwrap();
    probe.started.notified().await;
    client.send("Later").await.unwrap();
    client.close().await.unwrap();
    let items = rest(&mut stream).await;
    assert_eq!(results_of(&items), 1);
    assert!(matches!(items.last(), Some(Ok(Message::Result(_)))));
    assert!(
        api.requests()
            .iter()
            .all(|r| !r.body.to_string().contains("Later")),
        "no request holds Later"
    );
}

#[tokio::test]
async fn ts_01084_close_an_idle_session() {
    let api = MockApi::start().await.unwrap();
    api.push(ok("msg_1"));
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, false).await;
    client.send("First").await.unwrap();
    next_result(&mut stream).await;
    client.close().await.unwrap();
    assert!(next_item(&mut stream).await.is_none());
}

#[tokio::test]
async fn ts_01085_send_and_interrupt_after_close_or_cancel_fail() {
    for cancel in [false, true] {
        let api = MockApi::start().await.unwrap();
        api.push(ok("msg_1"));
        let probe = Probe::default();
        let (client, mut stream) = open(&api, &probe, false).await;
        client.send("First").await.unwrap();
        next_result(&mut stream).await;
        if cancel {
            client.cancel();
        } else {
            client.close().await.unwrap();
        }
        let send = client.send("Hi").await.expect_err("send refused");
        assert!(matches!(send, Error::SessionClosed));
        assert_eq!(send.code(), "ERR-SES-003");
        let interrupt = client.interrupt().await.expect_err("interrupt refused");
        assert!(matches!(interrupt, Error::SessionClosed));
        assert_eq!(api.requests().len(), 1, "no further request");
    }
}

#[tokio::test]
async fn ts_01107_close_after_the_session_was_closed_or_cancelled() {
    for cancel in [false, true] {
        let api = MockApi::start().await.unwrap();
        api.push(ok("msg_1"));
        let probe = Probe::default();
        let (client, mut stream) = open(&api, &probe, false).await;
        client.send("First").await.unwrap();
        next_result(&mut stream).await;
        if cancel {
            client.cancel();
        } else {
            client.close().await.unwrap();
        }
        rest(&mut stream).await;
        tokio::time::timeout(BOUND, client.close())
            .await
            .expect("close completes")
            .unwrap();
        assert!(next_item(&mut stream).await.is_none());
        assert_eq!(api.requests().len(), 1);
    }
}

#[tokio::test]
async fn ts_01108_two_clones_close_a_running_session_at_the_same_time() {
    let api = MockApi::start().await.unwrap();
    api.push(slow_call("msg_1", "toolu_A"));
    let probe = Probe::default();
    let (client, mut stream) = open(&api, &probe, false).await;
    client.send("Go").await.unwrap();
    probe.started.notified().await;
    let other = client.clone();
    let (a, b) = tokio::join!(client.close(), other.close());
    a.unwrap();
    b.unwrap();
    let items = rest(&mut stream).await;
    assert_eq!(results_of(&items), 1);
    match items.last() {
        Some(Ok(Message::Result(result))) => {
            assert_eq!(result.terminal_reason, Some(TerminalReason::AbortedTools));
        }
        other => panic!("the result last: {other:?}"),
    }
}

// --- C001-TS-03024: a handler watching its cancellation ----------------------------------------

#[derive(Clone, Copy, Debug)]
enum Event {
    Interrupt,
    Cancel,
    DropStream,
    DropClient,
}

#[tokio::test]
async fn ts_03024_the_handler_sees_cancellation_and_its_future_is_dropped() {
    for event in [
        Event::Interrupt,
        Event::Cancel,
        Event::DropStream,
        Event::DropClient,
    ] {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(&tool_call(
            "msg_1",
            "toolu_R",
            "ro_sleep",
            &json!({"wait_ms": 60_000}),
        )));
        api.push(ok("msg_2"));
        let probe = Probe::default();
        let (client, stream) = open(&api, &probe, false).await;
        client.send("Go").await.unwrap();
        probe.started.notified().await;
        let at = Instant::now();
        let mut keep = Some(stream);
        let mut keep_client = Some(client);
        match event {
            Event::Interrupt => keep_client.as_ref().unwrap().interrupt().await.unwrap(),
            Event::Cancel => keep_client.as_ref().unwrap().cancel(),
            Event::DropStream => drop(keep.take()),
            Event::DropClient => drop(keep_client.take()),
        }
        tokio::time::timeout(BOUND, async {
            while probe.events.lock().unwrap().len() < 2 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("{event:?}: {:?}", probe.events.lock().unwrap()));
        assert_eq!(
            *probe.events.lock().unwrap(),
            ["cancelled", "dropped"],
            "{event:?}"
        );
        let seen = probe.cancelled_at.lock().unwrap().expect("seen");
        assert!(seen.duration_since(at) < BOUND, "{event:?}");
    }
}
