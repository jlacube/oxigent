//! Session calls through `query()` against the mock Messages API server, with the session's real
//! tools and a recording permission callback (C001-TC-113, C001-TC-115): each model turn requests
//! one call, and the outcome is read from the callback's requests and the tool results.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use oxigent::{
    BoxFuture, HandlerError, OptionsBuilder, PermissionDecision, PermissionHandler,
    PermissionRequest, PermissionUpdateKind,
};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::{Value, json};

use super::{SCRUBBED, against, run, temp_dir, text_response, tool_call};

/// `builder` with programmatic settings holding `permissions` (ask rules among them), the host's
/// credential, base-URL and proxy variables still emptied as [`against`] does.
pub fn with_permissions(builder: OptionsBuilder, permissions: &Value) -> OptionsBuilder {
    let env: serde_json::Map<String, Value> = SCRUBBED
        .iter()
        .map(|k| ((*k).to_owned(), json!("")))
        .collect();
    builder.settings_json(json!({"env": env, "permissions": permissions}).to_string())
}

/// A check the callback runs inside its handler, before it answers.
pub type Probe = Arc<dyn Fn() -> bool + Send + Sync>;

/// The recording permission callback: with `accept_first`, it answers the first call with allow
/// and its suggestions; every other call is denied. A probe runs inside the handler on each call.
#[derive(Clone, Default)]
pub struct Callback {
    accept_first: bool,
    probe: Option<Probe>,
    calls: Arc<Mutex<Vec<PermissionRequest>>>,
    probed: Arc<Mutex<Vec<bool>>>,
}

impl Callback {
    /// Allow with the suggestions first, then deny.
    pub fn accepting() -> Self {
        Self {
            accept_first: true,
            ..Self::default()
        }
    }

    /// The callback running `probe` inside its handler on each call.
    pub fn probing(self, probe: Probe) -> Self {
        Self {
            probe: Some(probe),
            ..self
        }
    }

    /// The probe's results, one per call.
    pub fn probed(&self) -> Vec<bool> {
        self.probed.lock().unwrap().clone()
    }
}

impl PermissionHandler for Callback {
    fn decide(
        &self,
        request: PermissionRequest,
    ) -> BoxFuture<'static, Result<PermissionDecision, HandlerError>> {
        if let Some(probe) = &self.probe {
            self.probed.lock().unwrap().push(probe());
        }
        let mut calls = self.calls.lock().unwrap();
        let decision = if self.accept_first && calls.is_empty() {
            PermissionDecision::allow_with_updates(request.suggestions.clone())
        } else {
            PermissionDecision::Deny {
                message: "denied by the test".to_owned(),
                interrupt: false,
            }
        };
        calls.push(request);
        Box::pin(async move { Ok(decision) })
    }
}

/// The expected outcome of a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// A rule denies it; the callback is not asked.
    Denied,
    /// The callback is asked.
    Asked,
    /// The callback is asked with an empty suggestion list.
    AskedNoSuggestion,
    /// It runs without the callback.
    Silent,
}
pub use Outcome::{Asked, AskedNoSuggestion, Denied, Silent};

/// What a run observed: the callback's requests and the tool result of each call.
pub struct Ran {
    pub calls: Vec<PermissionRequest>,
    pub results: Vec<Value>,
}

/// W: a fresh primary working directory holding `a.txt`.
pub fn workdir(name: &str) -> PathBuf {
    let w = temp_dir(name);
    std::fs::write(w.join("a.txt"), "a\n").unwrap();
    w
}

/// A directory under the temporary root, outside W, standing for `/srv/h` or `/home/u`.
pub fn outside(name: &str) -> String {
    temp_dir(name).to_string_lossy().into_owned()
}

fn tool_result(requests: &[RecordedRequest], tool_use_id: &str) -> Value {
    requests
        .iter()
        .rev()
        .find_map(|r| {
            r.body["messages"].as_array()?.iter().rev().find_map(|m| {
                m["content"]
                    .as_array()?
                    .iter()
                    .find(|c| c["type"] == "tool_result" && c["tool_use_id"] == tool_use_id)
                    .cloned()
            })
        })
        .unwrap_or_else(|| panic!("a tool result for {tool_use_id}"))
}

/// Runs the model's `calls` (tool name and input) in W, one per turn, with the options that
/// `setup` adds.
pub async fn calls(
    w: &Path,
    calls: &[(&str, Value)],
    callback: Callback,
    setup: impl FnOnce(OptionsBuilder) -> OptionsBuilder,
) -> Ran {
    let api = MockApi::start().await.unwrap();
    for (i, (tool, input)) in calls.iter().enumerate() {
        api.push(Response::sse(&tool_call(
            &format!("msg_{i}"),
            &format!("toolu_{i}"),
            tool,
            input,
        )));
    }
    api.push(Response::sse(&text_response("msg_end", "done")));
    let builder = against(&api.base_url(), "calls")
        .cwd(w)
        .tools(["Bash", "Read", "Write"])
        .can_use_tool(callback.clone());
    run("Run it", setup(builder).build().unwrap()).await;
    let requests = api.requests();
    let results = (0..calls.len())
        .map(|i| tool_result(&requests, &format!("toolu_{i}")))
        .collect();
    let calls = callback.calls.lock().unwrap().clone();
    Ran { calls, results }
}

/// Runs one Bash call.
pub async fn bash(
    w: &Path,
    command: &str,
    setup: impl FnOnce(OptionsBuilder) -> OptionsBuilder,
) -> Ran {
    calls(
        w,
        &[("Bash", json!({"command": command}))],
        Callback::default(),
        setup,
    )
    .await
}

/// The outcome a one-call run shows.
pub fn outcome_of(ran: &Ran) -> Outcome {
    let failed = ran.results[0]["is_error"] == true;
    match ran.calls.as_slice() {
        [] if failed => Denied,
        [] => Silent,
        [request] if request.suggestions.is_empty() => AskedNoSuggestion,
        _ => Asked,
    }
}

/// Checks the outcome of a one-call run.
pub fn check(ran: &Ran, outcome: Outcome, row: &str) {
    let failed = ran.results[0]["is_error"] == true;
    let asked = ran.calls.len();
    let detail = format!("{row}: asked {asked}, result {}", ran.results[0]);
    match outcome {
        Denied => assert!(asked == 0 && failed, "{detail}"),
        Asked => assert_eq!(asked, 1, "{detail}"),
        AskedNoSuggestion => {
            assert_eq!(asked, 1, "{detail}");
            assert!(ran.calls[0].suggestions.is_empty(), "{detail}");
        }
        Silent => assert!(asked == 0 && !failed, "{detail}"),
    }
}

/// The rule texts of a request's suggestions.
pub fn suggested(request: &PermissionRequest) -> Vec<String> {
    request
        .suggestions
        .iter()
        .flat_map(|u| match &u.kind {
            PermissionUpdateKind::AddRules { rules, .. } => {
                rules.iter().map(ToString::to_string).collect()
            }
            _ => Vec::new(),
        })
        .collect()
}
