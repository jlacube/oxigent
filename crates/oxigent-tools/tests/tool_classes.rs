//! C001-T-066, C001-TS-03034: two consecutive calls of each built-in tool, through the real
//! dispatcher, with each built-in's own read-only classification (C001-REQ-0319, C001-REQ-0320).
//! The harness wraps every built-in handler so that a call takes 300 ms and records its start
//! and end; read-only tools overlap, mutating tools do not.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use oxigent_core::permission::gate::AllowAll;
use oxigent_core::process::shell::{HostEnv, SessionShell};
use oxigent_core::tools::dispatch::{
    CallContext, CallOutput, DispatchTool, Dispatcher, ToolCall, ToolHandler,
};
use oxigent_core::tools::schema::compile;
use oxigent_model::mock::MockModelClient;
use oxigent_model::net::test_connector::RecordingConnector;
use oxigent_model::seam::BoxFuture;
use oxigent_model::table::PriorRead;
use oxigent_protocol::SessionId;
use oxigent_tools::read_state::ReadState;
use oxigent_tools::write::PriorReadRule;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

/// A built-in handler's name and classification, a call taking 300 ms, its interval recorded.
struct Delayed {
    inner: Arc<dyn ToolHandler>,
    intervals: Arc<Mutex<Vec<(Instant, Instant)>>>,
}

impl ToolHandler for Delayed {
    fn name(&self) -> &str {
        self.inner.name()
    }

    fn read_only(&self) -> bool {
        self.inner.read_only()
    }

    fn call(
        &self,
        _input: Value,
        _ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let intervals = Arc::clone(&self.intervals);
        Box::pin(async move {
            let start = Instant::now();
            tokio::time::sleep(Duration::from_millis(300)).await;
            intervals.lock().unwrap().push((start, Instant::now()));
            Ok(CallOutput {
                content: Vec::new(),
                is_error: false,
                error_kind: None,
            })
        })
    }
}

/// Every built-in handler, as the facade builds them.
fn built_ins() -> Vec<Arc<dyn ToolHandler>> {
    let state = Arc::new(ReadState::default());
    let prior = || PriorReadRule {
        rule: PriorRead::Required,
        read_approved: None,
    };
    let fetch = oxigent_tools::web_fetch::fetch::FetchConfig::direct(
        Arc::new(RecordingConnector::new()),
        oxigent_model::tls::client_config(Vec::new()).unwrap(),
        "oxigent/test",
    );
    let model = Arc::new(MockModelClient::new());
    let ledger = Arc::new(oxigent_core::session::ledger::SecondaryLedger::new());
    vec![
        Arc::new(oxigent_tools::read::ReadTool::new(Arc::clone(&state))),
        Arc::new(oxigent_tools::write::WriteTool::new(
            Arc::clone(&state),
            prior(),
        )),
        Arc::new(oxigent_tools::edit::EditTool::new(
            Arc::clone(&state),
            prior(),
        )),
        Arc::new(oxigent_tools::glob::GlobTool::new(None)),
        Arc::new(oxigent_tools::grep::GrepTool::new(None)),
        Arc::new(oxigent_tools::bash::BashTool::new(Arc::new(
            SessionShell::new(None, HostEnv::from_process()),
        ))),
        Arc::new(oxigent_tools::web_fetch::tool::WebFetchTool::new(
            fetch,
            model.clone(),
            "h",
        )),
        Arc::new(oxigent_tools::web_search::WebSearchTool::new(
            model, ledger, "m",
        )),
    ]
}

#[tokio::test]
async fn tool_classes_two_consecutive_calls_ts_03034() {
    let mut seen = Vec::new();
    for inner in built_ins() {
        let name = inner.name().to_owned();
        let intervals: Arc<Mutex<Vec<(Instant, Instant)>>> = Arc::default();
        let tool = DispatchTool {
            handler: Arc::new(Delayed {
                inner,
                intervals: Arc::clone(&intervals),
            }),
            schema: Arc::new(compile(&json!({"type": "object"})).unwrap()),
        };
        let dispatcher = Dispatcher::new(
            vec![tool],
            Arc::new(AllowAll),
            SessionId::new_random(),
            std::env::temp_dir(),
        );
        let calls = (0..2)
            .map(|i| ToolCall {
                id: format!("toolu_{i}"),
                name: name.clone(),
                input: json!({}),
            })
            .collect();
        dispatcher.dispatch(calls, &CancellationToken::new()).await;
        let runs = intervals.lock().unwrap().clone();
        assert_eq!(runs.len(), 2, "{name}");
        let (a, b) = (runs[0], runs[1]);
        let overlap = a.0 < b.1 && b.0 < a.1;
        let read_only = matches!(
            name.as_str(),
            "Read" | "Glob" | "Grep" | "WebFetch" | "WebSearch"
        );
        assert_eq!(overlap, read_only, "{name}: {runs:?}");
        seen.push(name);
    }
    assert_eq!(
        seen,
        [
            "Read",
            "Write",
            "Edit",
            "Glob",
            "Grep",
            "Bash",
            "WebFetch",
            "WebSearch"
        ]
    );
}
