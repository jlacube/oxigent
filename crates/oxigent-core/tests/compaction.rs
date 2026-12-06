//! C001-TC-075 (C001-T-074): client-side compaction through the session with the mocked model
//! client: the threshold trigger, the summary request, the compacting status, the compact
//! boundary and the transcript record (C001-REQ-1001, C001-REQ-1003 to C001-REQ-1005,
//! C001-REQ-1010; `40-domain/state-machines.md` §6), and the compaction-summary part of
//! C001-TS-0908. The model IDs `test-model-200k` and `test-model-1m` are not in the capability
//! table, so their window is the 200 000-token fallback and their threshold 167 000 tokens
//! (C001-REQ-1002). The tool calls of the scenarios use the fixture tool `echo`: the trigger
//! depends on the response's context size, not on the tool. The `anthropic-beta` header is
//! never set by the model client (`crates/oxigent-model/src/auth.rs`); the body is checked here.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/src/schema.rs"]
mod schema;

mod common;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use common::*;
use futures_util::StreamExt;
use oxigent_core::context::compact;
use oxigent_core::session::{MessageStream, SessionHandle, SessionSpec, start_client, start_query};
use oxigent_core::store::transcript::Transcript;
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::seam::ModelFailure;
use oxigent_protocol::{Message, Status, SystemMessage, TerminalReason};
use serde_json::{Value, json};

const MODEL: &str = "test-model-200k";

/// A response of `MODEL` whose context size is `size` (input `size - 1`, output 1).
fn sized(id: &str, blocks: &[Value], stop: &str, size: u64) -> Turn {
    response_full(
        MODEL,
        id,
        blocks,
        stop,
        json!({"input_tokens": size - 1, "output_tokens": 0}),
        json!({"output_tokens": 1}),
    )
}

/// A small response of `MODEL`.
fn small(id: &str, blocks: &[Value], stop: &str) -> Turn {
    sized(id, blocks, stop, 100)
}

fn summary() -> Turn {
    small("msg_sum", &[text("SUMMARY-ALPHA")], "end_turn")
}

fn spec() -> SessionSpec {
    let mut spec = spec_with(&[Echo::new("echo")]);
    spec.init.model = MODEL.into();
    spec
}

/// Whether a request body is a summary request: its last user content is the compaction prompt.
fn is_summary(body: &Value) -> bool {
    body["messages"]
        .as_array()
        .and_then(|m| m.last())
        .and_then(|m| m["content"].as_array())
        .and_then(|c| c.last())
        .is_some_and(|b| b["text"] == compact::prompt_text())
}

fn bodies(mock: &MockModelClient) -> Vec<Value> {
    mock.requests().into_iter().map(|r| r.body).collect()
}

fn holds(body: &Value, needle: &str) -> bool {
    body["messages"].to_string().contains(needle)
}

const HISTORY: [&str; 6] = ["H1", "H2", "H3", "H4", "H5", "H6"];

/// A `Client` session whose history holds the messages "H1" to "H6": three turns whose prompts
/// are H1, H3, H5 and whose answers are H2, H4, H6.
async fn with_history(
    spec: SessionSpec,
    mock: &Arc<MockModelClient>,
) -> (SessionHandle, MessageStream) {
    for answer in ["H2", "H4", "H6"] {
        mock.push(small(&format!("msg_{answer}"), &[text(answer)], "end_turn"));
    }
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let (handle, mut stream) = start_client(spec, client);
    for prompt in ["H1", "H3", "H5"] {
        handle.send(prompt.to_owned()).await.unwrap();
        until_result(&mut stream).await;
    }
    (handle, stream)
}

async fn until_result(stream: &mut MessageStream) -> Vec<Message> {
    let mut seen = Vec::new();
    while let Some(message) = stream.next().await {
        let done = matches!(message, Message::Result(_));
        seen.push(message);
        if done {
            return seen;
        }
    }
    panic!("the stream ended before a result");
}

fn statuses(messages: &[Message]) -> Vec<(usize, Option<Status>)> {
    messages
        .iter()
        .enumerate()
        .filter_map(|(i, m)| match m {
            Message::System(SystemMessage::Status(s)) => Some((i, s.status.clone())),
            _ => None,
        })
        .collect()
}

fn boundaries(messages: &[Message]) -> Vec<(usize, u64, String)> {
    messages
        .iter()
        .enumerate()
        .filter_map(|(i, m)| match m {
            Message::System(SystemMessage::CompactBoundary(b)) => Some((
                i,
                b.compact_metadata.pre_tokens,
                serde_json::to_value(&b.compact_metadata.trigger)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_owned(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn golden_the_compaction_prompt_names_its_version() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("prompts/compaction.md");
    let file = std::fs::read_to_string(path).unwrap();
    assert!(!file.contains('\r'));
    let (header, body) = file.split_once('\n').unwrap();
    assert_eq!(header, "<!-- oxigent prompt: compaction, version 1 -->");
    assert_eq!(compact::prompt_header(), header);
    assert_eq!(compact::PROMPT_VERSION, "compaction/1");
    assert_eq!(compact::prompt_text(), body.strip_suffix('\n').unwrap());
}

#[tokio::test]
async fn ts_1001_1009_threshold_mid_turn_compacts_before_the_continuation() {
    let mock = Arc::new(MockModelClient::new());
    let (handle, mut stream) = with_history(spec(), &mock).await;
    mock.push(sized(
        "msg_t",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
        170_000,
    ));
    mock.push(summary());
    mock.push(small("msg_c", &[text("continued")], "end_turn"));
    mock.push(small("msg_n", &[text("next turn")], "end_turn"));
    handle.send("go".to_owned()).await.unwrap();
    let messages = until_result(&mut stream).await;
    handle.send("later".to_owned()).await.unwrap();
    until_result(&mut stream).await;
    let all = bodies(&mock);
    assert_eq!(all.len(), 7);
    // Request 4 carried the tool call's response; the next one is the summary request.
    let summary_request = &all[4];
    assert!(is_summary(summary_request));
    assert_eq!(summary_request["model"], MODEL);
    let text = summary_request["messages"].to_string();
    let mut last = 0;
    for h in HISTORY {
        let at = text
            .find(h)
            .unwrap_or_else(|| panic!("{h} in the summary request"));
        assert!(at >= last, "{h} in order");
        last = at;
    }
    assert!(summary_request.get("context_management").is_none());
    // Every later request holds the summary and none of the history.
    for body in &all[5..] {
        assert!(holds(body, "SUMMARY-ALPHA"));
        for h in HISTORY {
            assert!(!holds(body, h), "{h} after the compaction");
        }
    }
    // The continuation keeps the call and its result.
    assert!(holds(&all[5], "\"tool_use_id\":\"t1\""));
    assert!(
        matches!(messages.last(), Some(Message::Result(r)) if r.terminal_reason == Some(TerminalReason::Completed))
    );
    drop(handle);
}

#[tokio::test]
async fn ts_1002_1011_threshold_at_the_end_of_a_turn_compacts_before_the_next_turn() {
    let mock = Arc::new(MockModelClient::new());
    mock.push(sized("msg_1", &[text("H2")], "end_turn", 170_000));
    mock.push(summary());
    mock.push(small("msg_2", &[text("done")], "end_turn"));
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let (handle, mut stream) = start_client(spec(), client);
    handle.send("H1".to_owned()).await.unwrap();
    until_result(&mut stream).await;
    assert_eq!(
        mock.requests().len(),
        1,
        "no summary request during the turn"
    );
    handle.send("Next step".to_owned()).await.unwrap();
    until_result(&mut stream).await;
    let all = bodies(&mock);
    assert!(is_summary(&all[1]));
    assert!(holds(&all[1], "H1") && holds(&all[1], "H2"));
    assert!(!holds(&all[1], "Next step"));
    assert!(holds(&all[2], "SUMMARY-ALPHA") && holds(&all[2], "Next step"));
    assert!(!holds(&all[2], "H1") && !holds(&all[2], "H2"));
    drop(handle);
}

#[tokio::test]
async fn ts_1003_compaction_starts_at_the_threshold_not_below_it() {
    for (size, summaries) in [(166_999, 0), (167_000, 1)] {
        let mock = Arc::new(MockModelClient::new());
        mock.push(sized(
            "msg_t",
            &[echo_call("t1", json!({"text": "x"}))],
            "tool_use",
            size,
        ));
        if summaries == 1 {
            mock.push(summary());
        }
        mock.push(small("msg_c", &[text("done")], "end_turn"));
        let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
        collect(start_query(spec(), client, prompt("go"))).await;
        let count = bodies(&mock).iter().filter(|b| is_summary(b)).count();
        assert_eq!(count, summaries, "size {size}");
    }
}

#[tokio::test]
async fn ts_1004_parallel_tool_results_lead_to_a_single_compaction() {
    let mock = Arc::new(MockModelClient::new());
    let calls: Vec<Value> = (1..=4)
        .map(|i| echo_call(&format!("t{i}"), json!({"text": format!("r{i}")})))
        .collect();
    mock.push(sized("msg_t", &calls, "tool_use", 170_000));
    mock.push(summary());
    mock.push(small("msg_c", &[text("done")], "end_turn"));
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    collect(start_query(spec(), client, prompt("go"))).await;
    let all = bodies(&mock);
    assert_eq!(all.iter().filter(|b| is_summary(b)).count(), 1);
    let continuation = all.last().unwrap();
    for i in 1..=4 {
        assert!(
            holds(continuation, &format!("\"tool_use_id\":\"t{i}\"")),
            "t{i}"
        );
    }
}

#[tokio::test]
async fn ts_1010_the_summary_request_goes_to_the_current_model() {
    let mut spec = spec();
    spec.init.model = "test-model-1m".into();
    spec.fallback_models = vec![MODEL.into()];
    let mock = Arc::new(MockModelClient::new());
    // A refusal switches to the fallback (C001-REQ-0214); its response reaches the threshold.
    mock.push(response_full(
        "test-model-1m",
        "msg_r",
        &[],
        "refusal",
        json!({"input_tokens": 10, "output_tokens": 0}),
        json!({"output_tokens": 1}),
    ));
    mock.push(sized(
        "msg_t",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
        170_000,
    ));
    mock.push(summary());
    mock.push(small("msg_c", &[text("done")], "end_turn"));
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    collect(start_query(spec, client, prompt("go"))).await;
    let all = bodies(&mock);
    let summary_request = all.iter().find(|b| is_summary(b)).unwrap();
    assert_eq!(summary_request["model"], MODEL);
}

#[tokio::test]
async fn ts_1012_1015_status_compacting_then_cleared_and_one_boundary() {
    let mock = Arc::new(MockModelClient::new());
    // Usage of C001-TS-1015: 150 000 + 5 000 + 10 000 + 2 000 = 167 000.
    mock.push(response_full(
        MODEL,
        "msg_t",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
        json!({"input_tokens": 150_000, "cache_creation_input_tokens": 5_000,
            "cache_read_input_tokens": 10_000, "output_tokens": 0}),
        json!({"output_tokens": 2_000}),
    ));
    mock.push(summary());
    mock.push(small("msg_c", &[text("done")], "end_turn"));
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let messages = collect(start_query(spec(), client, prompt("go"))).await;
    let statuses = statuses(&messages);
    assert_eq!(statuses.len(), 2, "{statuses:?}");
    assert_eq!(statuses[0].1, Some(Status::Compacting));
    assert_eq!(statuses[1].1, None);
    let boundaries = boundaries(&messages);
    assert_eq!(boundaries.len(), 1);
    let (at, pre_tokens, trigger) = &boundaries[0];
    assert_eq!((*pre_tokens, trigger.as_str()), (167_000, "auto"));
    // C001-TS-1219: "compacting", then the status without a status, then the boundary.
    assert!(statuses[0].0 < statuses[1].0 && statuses[1].0 < *at);
}

fn rejected(status: u16, error_type: &str, message: &str) -> Turn {
    Turn::failure(ModelFailure::Status {
        status,
        retry_after: None,
        error_type: Some(error_type.to_owned()),
        message: message.to_owned(),
    })
}

#[tokio::test]
async fn ts_1013_the_status_is_cleared_when_the_summary_request_fails() {
    let mock = Arc::new(MockModelClient::new());
    mock.push(sized(
        "msg_t",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
        170_000,
    ));
    mock.push(rejected(400, "invalid_request_error", "bad summary"));
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let messages = collect(start_query(spec(), client, prompt("go"))).await;
    let statuses = statuses(&messages);
    assert_eq!(
        statuses.iter().map(|s| s.1.clone()).collect::<Vec<_>>(),
        [Some(Status::Compacting), None]
    );
    let result = messages.len() - 1;
    assert!(statuses[1].0 < result);
    assert!(boundaries(&messages).is_empty());
    let r = result_of(&messages);
    assert_eq!(r.terminal_reason, Some(TerminalReason::ApiError));
    assert!(r.is_error);
}

#[tokio::test]
async fn ts_1014_a_compaction_caused_by_a_context_window_rejection_reports_the_status() {
    let mock = Arc::new(MockModelClient::new());
    let (handle, mut stream) = with_history(spec(), &mock).await;
    mock.push(rejected(
        400,
        "invalid_request_error",
        "prompt is too long: 210000 tokens > 200000 maximum",
    ));
    mock.push(summary());
    mock.push(small("msg_c", &[text("done")], "end_turn"));
    handle.send("go".to_owned()).await.unwrap();
    let messages = until_result(&mut stream).await;
    let statuses = statuses(&messages);
    assert_eq!(
        statuses.first().map(|s| s.1.clone()),
        Some(Some(Status::Compacting))
    );
    let all = bodies(&mock);
    assert!(
        is_summary(&all[4]),
        "the summary request follows the rejection"
    );
    assert!(holds(&all[5], "SUMMARY-ALPHA") && holds(&all[5], "go"));
    assert_eq!(
        result_of(&messages).terminal_reason,
        Some(TerminalReason::Completed)
    );
    drop(handle);
}

#[tokio::test]
async fn ts_1016_boundary_after_a_model_context_window_exceeded_stop() {
    let mock = Arc::new(MockModelClient::new());
    let (handle, mut stream) = with_history(spec(), &mock).await;
    mock.push(sized(
        "msg_w",
        &[text("cut")],
        "model_context_window_exceeded",
        199_500,
    ));
    mock.push(summary());
    mock.push(small("msg_c", &[text("done")], "end_turn"));
    handle.send("go".to_owned()).await.unwrap();
    let messages = until_result(&mut stream).await;
    let boundaries = boundaries(&messages);
    assert_eq!(boundaries.len(), 1);
    assert_eq!(
        (boundaries[0].1, boundaries[0].2.as_str()),
        (199_500, "auto")
    );
    assert_eq!(
        result_of(&messages).terminal_reason,
        Some(TerminalReason::Completed)
    );
    drop(handle);
}

/// A working directory and a storage directory, removed when dropped.
struct Dirs(PathBuf);

impl Dirs {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "oxigent-compaction-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("proj")).unwrap();
        Self(root)
    }

    fn persisted(&self, mut spec: SessionSpec) -> SessionSpec {
        let cwd = self.0.join("proj");
        spec.init.cwd.clone_from(&cwd);
        spec.transcript = Some(Arc::new(Transcript::new(
            &self.0.join("store"),
            &cwd,
            spec.session_id,
        )));
        spec
    }

    fn transcripts(&self) -> Vec<PathBuf> {
        let mut found = Vec::new();
        for project in std::fs::read_dir(self.0.join("store").join("projects"))
            .into_iter()
            .flatten()
            .flatten()
        {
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
        found
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn records(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// A persisted session with history H1 to H6, then a turn whose response reaches the threshold;
/// `summary_turn` answers the summary request. Returns the transcript's records before that turn,
/// all its records after it, and the turn's messages.
async fn persisted_compaction(
    dirs: &Dirs,
    summary_turn: Turn,
) -> (usize, Vec<Value>, Vec<Message>) {
    let mock = Arc::new(MockModelClient::new());
    let (handle, mut stream) = with_history(dirs.persisted(spec()), &mock).await;
    let file = dirs.transcripts().pop().unwrap();
    let before = records(&file).len();
    mock.push(sized(
        "msg_t",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
        170_000,
    ));
    mock.push(summary_turn);
    mock.push(small("msg_c", &[text("done")], "end_turn"));
    handle.send("go".to_owned()).await.unwrap();
    let messages = until_result(&mut stream).await;
    drop(handle);
    while stream.next().await.is_some() {}
    (before, records(&file), messages)
}

#[tokio::test]
async fn ts_1033_boundary_and_summary_are_appended_to_the_transcript() {
    let dirs = Dirs::new("1033");
    let (before, all, messages) = persisted_compaction(&dirs, summary()).await;
    let boundary = boundaries(&messages)[0].clone();
    let compactions: Vec<(usize, &Value)> = all
        .iter()
        .enumerate()
        .filter(|(_, r)| r["kind"] == "compaction")
        .collect();
    assert_eq!(compactions.len(), 1);
    let (at, record) = compactions[0];
    assert!(at >= before, "after the first {before} records");
    assert_eq!(record["trigger"], "auto");
    assert_eq!(record["summary"], "SUMMARY-ALPHA");
    assert_eq!(record["pre_tokens"], boundary.1);
    let uuid = match &messages[boundary.0] {
        Message::System(SystemMessage::CompactBoundary(b)) => b.uuid.to_string(),
        _ => unreachable!(),
    };
    assert_eq!(record["boundary_uuid"], uuid);
}

#[tokio::test]
async fn ts_1034_no_transcript_is_written_when_persistence_is_off() {
    let dirs = Dirs::new("1034");
    let mock = Arc::new(MockModelClient::new());
    mock.push(sized(
        "msg_t",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
        170_000,
    ));
    mock.push(summary());
    mock.push(small("msg_c", &[text("done")], "end_turn"));
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let messages = collect(start_query(spec(), client, prompt("go"))).await;
    assert_eq!(boundaries(&messages).len(), 1, "the compaction ran");
    assert!(dirs.transcripts().is_empty());
    assert!(!dirs.0.join("store").exists());
}

#[tokio::test]
async fn ts_1035_a_failed_compaction_appends_no_boundary() {
    let dirs = Dirs::new("1035");
    let (_, all, _) =
        persisted_compaction(&dirs, rejected(400, "invalid_request_error", "bad summary")).await;
    assert!(all.iter().all(|r| r["kind"] != "compaction"));
    assert!(!all.iter().any(|r| r.to_string().contains("SUMMARY-ALPHA")));
}

#[tokio::test]
async fn ts_0908_compaction_part_every_line_is_one_documented_record() {
    let schemas = schema::Schemas::published().expect("schemas/v1 loads");
    let dirs = Dirs::new("0908");
    let (_, all, _) = persisted_compaction(&dirs, summary()).await;
    assert!(all.iter().any(|r| r["kind"] == "compaction"));
    for record in &all {
        schemas.assert_valid("transcript-record.schema.json", record);
    }
}

#[tokio::test]
async fn module_check_a_resume_after_a_compaction_restores_the_summary_and_the_tail() {
    let dirs = Dirs::new("restore");
    let (_, _, _) = persisted_compaction(&dirs, summary()).await;
    let file = dirs.transcripts().pop().unwrap();
    let restored = oxigent_core::store::restore::read_blocking(&file).unwrap();
    let history = Value::Array(restored.history.clone()).to_string();
    assert!(history.contains("SUMMARY-ALPHA"));
    for h in HISTORY {
        assert!(!history.contains(h), "{h}");
    }
    // The call and its result kept by the compaction, then the answer that followed.
    assert!(history.contains("\"tool_use_id\":\"t1\"") && history.contains("done"));
}

// C001-T-124: the threshold scenarios of the context account of C001-T-026, extension of
// C001-TC-024 (C001-TS-1005 to C001-TS-1008, C001-TS-1048 and C001-TS-1052 to C001-TS-1055;
// C001-REQ-1002, C001-REQ-1016, C001-REQ-1018). The settings rows C001-TS-1049, C001-TS-1050 and
// the options row C001-TS-1051 need the facade and run in
// `crates/oxigent-it/tests/compaction_threshold.rs`.

/// The release table with `test-model-1m` listed with a 1 000 000-token window, as the scenarios
/// of C001-REQ-1002 need a listed 1M model.
fn table_with_1m() -> &'static oxigent_model::table::ModelTable {
    static TABLE: std::sync::OnceLock<&'static oxigent_model::table::ModelTable> =
        std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../oxigent-model/data/model-table.json");
        let mut json: Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut model = json["models"]["claude-fable-5-2"].clone();
        model["context_window"] = json!(1_000_000);
        json["models"]["test-model-1m"] = model;
        let table = oxigent_model::table::ModelTable::parse(&json.to_string()).unwrap();
        Box::leak(Box::new(table))
    })
}

/// Runs one query on `model` with the configured threshold `configured`: a tool_use response of
/// context size `size` from the session's current model, then the continuation. `before` are
/// turns answered first (a fallback switch). Returns whether a summary request came between the
/// two and that request's model.
async fn threshold_row(
    model: &str,
    fallbacks: &[&str],
    configured: Option<u64>,
    before: Vec<Turn>,
    size: u64,
) -> Option<String> {
    let mut spec = spec();
    spec.table = table_with_1m();
    spec.init.model = model.into();
    spec.fallback_models = fallbacks.iter().map(|m| (*m).to_owned()).collect();
    spec.compaction_threshold = configured;
    let current = fallbacks.last().copied().unwrap_or(model);
    let mock = Arc::new(MockModelClient::new());
    let first = before.len();
    for turn in before {
        mock.push(turn);
    }
    mock.push(response_full(
        current,
        "msg_t",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
        json!({"input_tokens": size - 1, "output_tokens": 0}),
        json!({"output_tokens": 1}),
    ));
    mock.push(summary());
    mock.push(small("msg_c", &[text("done")], "end_turn"));
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    collect(start_query(spec, client, prompt("go"))).await;
    let all = bodies(&mock);
    // The request after the one the tool_use response answered.
    let next = &all[first + 1];
    is_summary(next).then(|| next["model"].as_str().unwrap().to_owned())
}

/// The turns of an overload of the primary model, retried until the retries run out (HTTP 529),
/// after which the session switches to the fallback (C001-REQ-0215).
fn overloaded() -> Vec<Turn> {
    let retries = spec().retry.max_retries;
    (0..=retries)
        .map(|_| rejected(529, "overloaded_error", "Overloaded"))
        .collect()
}

#[tokio::test]
async fn ts_1005_1007_a_listed_1m_model_compacts_at_967_000() {
    assert!(
        threshold_row("test-model-1m", &[], None, vec![], 967_000)
            .await
            .is_some()
    );
    assert!(
        threshold_row("test-model-1m", &[], None, vec![], 966_999)
            .await
            .is_none()
    );
}

#[tokio::test]
async fn ts_1006_an_unlisted_model_uses_a_200_000_window() {
    let model = "gateway/unlisted-model";
    assert!(
        threshold_row(model, &[], None, vec![], 166_999)
            .await
            .is_none()
    );
    assert!(
        threshold_row(model, &[], None, vec![], 167_000)
            .await
            .is_some()
    );
}

#[tokio::test]
async fn ts_1008_the_threshold_follows_the_model_after_a_fallback_switch() {
    let summary_model = threshold_row("test-model-1m", &[MODEL], None, overloaded(), 170_000).await;
    assert_eq!(summary_model.as_deref(), Some(MODEL));
}

#[tokio::test]
async fn ts_1048_threshold_set_in_the_query_options() {
    assert!(
        threshold_row(MODEL, &[], Some(150_000), vec![], 149_999)
            .await
            .is_none()
    );
    assert!(
        threshold_row(MODEL, &[], Some(150_000), vec![], 150_000)
            .await
            .is_some()
    );
}

#[tokio::test]
async fn ts_1052_a_threshold_of_exactly_100_000_is_accepted() {
    assert!(
        threshold_row(MODEL, &[], Some(100_000), vec![], 100_000)
            .await
            .is_some()
    );
}

#[tokio::test]
async fn ts_1053_configured_500_000_on_a_200_000_model_compacts_at_167_000() {
    assert!(
        threshold_row(MODEL, &[], Some(500_000), vec![], 167_000)
            .await
            .is_some()
    );
}

#[tokio::test]
async fn ts_1054_the_cap_follows_a_switch_to_a_smaller_fallback() {
    let summary_model = threshold_row(
        "test-model-1m",
        &[MODEL],
        Some(300_000),
        overloaded(),
        170_000,
    )
    .await;
    assert_eq!(summary_model.as_deref(), Some(MODEL));
}

#[tokio::test]
async fn ts_1055_configured_value_at_and_just_above_the_model_default() {
    for configured in [167_000, 167_001] {
        assert!(
            threshold_row(MODEL, &[], Some(configured), vec![], 167_000)
                .await
                .is_some(),
            "{configured}"
        );
    }
}
