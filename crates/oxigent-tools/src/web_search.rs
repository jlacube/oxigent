//! The WebSearch tool (C001-COMP-013; C001-T-065; C001-IF-012 §11, C001-IF-013, C001-IF-014 §6).
//!
//! A call sends one secondary request to the query's current model that declares the server-side
//! web search tool (never in agent-loop requests, C001-REQ-0620) with at most 8 uses and the
//! call's domain filter; the result lists each search result as `- <title> — <url>`,
//! de-duplicated by URL in the order the API returned them, without the encrypted content.
//! Both domain lists together are an error without a request (C001-REQ-0623); the 201st call of
//! a turn that would send a request is `limit_reached` (C001-REQ-0624); an API rejection of the
//! server tool is `server_tool_unavailable` with the API's cause (C001-REQ-0625). The usage of
//! each secondary request, its search count included, goes to the session's ledger
//! (C001-REQ-0627).
//!
//! **Tool version (C001-IF-014 §6 "verify", C001-ADR-001 follow-up 2):** checked against the
//! live documentation on 2026-12-01. The newest version, `web_search_20260209`, adds dynamic
//! filtering, which runs code on the server and exists only on some models; the secondary request
//! goes to whatever model the query uses, so the runtime pins the basic `web_search_20250305`,
//! which every model with web search accepts.

use std::sync::{Arc, Mutex, PoisonError};

use futures_util::StreamExt;
use oxigent_core::session::ledger::SecondaryLedger;
use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::seam::{BoxFuture, ModelClient, ModelFailure, ModelRequest};
use oxigent_model::usage::ResponseUsage;
use oxigent_protocol::ToolErrorKind;
use serde_json::{Value, json};

use crate::write::output;

/// The server-side web search tool type (C001-IF-014 §6).
pub const SERVER_TOOL: &str = "web_search_20250305";

/// The most backend searches of one call (C001-REQ-0621).
pub const MAX_USES: u32 = 8;

/// The most calls of a turn that send a request (C001-REQ-0624).
pub const TURN_LIMIT: usize = 200;

/// The `max_tokens` of the secondary request.
pub const SECONDARY_MAX_TOKENS: u32 = 4096;

/// The tool's description for the model, from its versioned file (C001-T-066).
pub fn description() -> &'static str {
    crate::descriptions::text("WebSearch")
}

/// The tool's input schema (C001-IF-013).
#[must_use]
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "required": ["query"],
        "properties": {
            "query": {"type": "string", "minLength": 2},
            "allowed_domains": {"type": "array", "items": {"type": "string", "minLength": 1}},
            "blocked_domains": {"type": "array", "items": {"type": "string", "minLength": 1}}
        },
        "additionalProperties": false
    })
}

/// The WebSearch tool of one session.
#[derive(Clone)]
pub struct WebSearchTool {
    client: Arc<dyn ModelClient>,
    ledger: Arc<SecondaryLedger>,
    start_model: String,
    /// (turn, calls of that turn that sent a request).
    sent: Arc<Mutex<(u64, usize)>>,
}

impl std::fmt::Debug for WebSearchTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebSearchTool")
            .field("start_model", &self.start_model)
            .finish_non_exhaustive()
    }
}

impl WebSearchTool {
    /// The tool: secondary requests by `client` to the model of the latest agent-loop request
    /// the ledger saw, or `start_model` before the first one.
    #[must_use]
    pub fn new(
        client: Arc<dyn ModelClient>,
        ledger: Arc<SecondaryLedger>,
        start_model: impl Into<String>,
    ) -> Self {
        Self {
            client,
            ledger,
            start_model: start_model.into(),
            sent: Arc::default(),
        }
    }

    /// Takes one request slot of the current turn; false at the limit.
    fn take_slot(&self) -> bool {
        let turn = self.ledger.turn();
        let mut sent = self.sent.lock().unwrap_or_else(PoisonError::into_inner);
        if sent.0 != turn {
            *sent = (turn, 0);
        }
        if sent.1 >= TURN_LIMIT {
            return false;
        }
        sent.1 += 1;
        true
    }

    async fn run(&self, input: &Value, ctx: &CallContext) -> CallOutput {
        let query = input["query"].as_str().unwrap_or_default();
        let list = |key: &str| input.get(key).and_then(Value::as_array).cloned();
        let (allowed, blocked) = (list("allowed_domains"), list("blocked_domains"));
        if allowed.is_some() && blocked.is_some() {
            return output(
                "Give allowed_domains or blocked_domains, not both.".to_owned(),
                Some(ToolErrorKind::InvalidInput),
            );
        }
        if !self.take_slot() {
            return output(
                "Search limit of 200 calls per turn reached.".to_owned(),
                Some(ToolErrorKind::LimitReached),
            );
        }
        let mut tool = json!({"type": SERVER_TOOL, "name": "web_search", "max_uses": MAX_USES});
        if let Some(domains) = allowed {
            tool["allowed_domains"] = Value::Array(domains);
        }
        if let Some(domains) = blocked {
            tool["blocked_domains"] = Value::Array(domains);
        }
        let model = self
            .ledger
            .model()
            .unwrap_or_else(|| self.start_model.clone());
        let body = json!({
            "model": model,
            "max_tokens": SECONDARY_MAX_TOKENS,
            "stream": true,
            "tools": [tool],
            "messages": [{
                "role": "user",
                "content": [{"type": "text", "text": format!("Search the web for: {query}")}]
            }]
        });
        let mut usage = ResponseUsage::default();
        let outcome = self.search(body, ctx, &mut usage).await;
        if usage.id.is_some() {
            // C001-REQ-0232 (D-061): priced by the model the request was sent to, not by the
            // model ID the answer names (a dated snapshot ID is not in the model table).
            usage.model = Some(model);
            self.ledger.push(usage);
        }
        match outcome {
            Ok(results) if results.is_empty() => output("No results found.".to_owned(), None),
            Ok(results) => {
                let lines: Vec<String> = results
                    .iter()
                    .map(|(title, url)| format!("- {title} — {url}"))
                    .collect();
                output(lines.join("\n"), None)
            }
            Err(out) => out,
        }
    }

    /// Sends the request, reads every event of the response (so its whole usage reaches the
    /// ledger, C001-REQ-0627) and collects (title, url) of the search results of every
    /// `web_search_tool_result` block. Error blocks are ignored when any result arrived; with no
    /// result, the first error block's code ends the call as a `network_failure`
    /// (C001-IF-012 §11 "Error blocks", Q-websearcherr-01). `server_tool_unavailable` is the HTTP
    /// 400 answer only.
    async fn search(
        &self,
        body: Value,
        ctx: &CallContext,
        usage: &mut ResponseUsage,
    ) -> Result<Vec<(String, String)>, CallOutput> {
        let failed = |e: &ModelFailure| match e {
            ModelFailure::Status {
                status, message, ..
            } if *status == 400 => output(
                format!("Web search is unavailable: {message}"),
                Some(ToolErrorKind::ServerToolUnavailable),
            ),
            ModelFailure::Status {
                status, message, ..
            } => output(
                format!("The search request failed (HTTP {status}): {message}"),
                Some(ToolErrorKind::NetworkFailure),
            ),
            // A URL in the cause shows its user info as `***@` (ERR-TOOL-020; errors.md "URLs in
            // texts", rule 2).
            other => output(
                oxigent_model::url_mask::mask_urls(&format!(
                    "The search request failed: {other:?}"
                )),
                Some(ToolErrorKind::NetworkFailure),
            ),
        };
        let mut stream = self
            .client
            .send(ModelRequest::new(body), ctx.cancel.clone())
            .await
            .map_err(|e| failed(&e))?;
        let mut results: Vec<(String, String)> = Vec::new();
        let mut first_error: Option<String> = None;
        while let Some(event) = stream.next().await {
            let event = event.map_err(|e| failed(&e))?;
            usage.observe(&event);
            let block = &event.data["content_block"];
            if event.data["type"] != "content_block_start"
                || block["type"] != "web_search_tool_result"
            {
                continue;
            }
            match &block["content"] {
                Value::Array(items) => {
                    for item in items {
                        let (Some(title), Some(url)) =
                            (item["title"].as_str(), item["url"].as_str())
                        else {
                            continue;
                        };
                        if !results.iter().any(|(_, u)| u == url) {
                            results.push((title.to_owned(), url.to_owned()));
                        }
                    }
                }
                error => {
                    first_error.get_or_insert_with(|| {
                        error["error_code"].as_str().unwrap_or("unknown").to_owned()
                    });
                }
            }
        }
        match first_error {
            Some(code) if results.is_empty() => Err(output(
                format!("The search failed: {code}"),
                Some(ToolErrorKind::NetworkFailure),
            )),
            _ => Ok(results),
        }
    }
}

impl ToolHandler for WebSearchTool {
    fn name(&self) -> &str {
        "WebSearch"
    }

    fn read_only(&self) -> bool {
        true
    }

    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let tool = self.clone();
        Box::pin(async move { Ok(tool.run(&input, &ctx).await) })
    }
}
