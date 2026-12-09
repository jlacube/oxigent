//! The WebFetch tool (C001-COMP-013; C001-T-064; C001-IF-012 §10, C001-IF-013; C001-ADR-012).
//!
//! Fetches the page through the fetch layer (checks, pinning, redirects, deadline, proxy
//! opt-in), checks the response (status, media type), reads the body ([`read_body`], which
//! C001-T-123 bounds and decodes), converts HTML with the runtime's own converter off the async
//! threads, caches the converted page per URL for 15 minutes on the tokio clock, cuts it to
//! 100 000 characters and answers the prompt through a secondary request with the `haiku` alias
//! (C001-REQ-0601 to C001-REQ-0611, C001-REQ-0617 to C001-REQ-0619). Failed fetches and failed
//! secondary requests are error results.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::StreamExt;
use oxigent_core::session::ledger::SecondaryLedger;
use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::seam::{BoxFuture, ModelClient, ModelFailure, ModelRequest};
use oxigent_model::usage::ResponseUsage;
use oxigent_protocol::ToolErrorKind;
use serde_json::{Value, json};

use super::direct::{FetchError, Page};
use super::fetch::{FetchConfig, Fetched, fetch};
use crate::write::output;

/// How long a converted page stays cached (C001-REQ-0619).
pub const CACHE_TTL: Duration = Duration::from_secs(15 * 60);

/// The most characters of a page the secondary request receives (C001-REQ-0609).
pub const PAGE_LIMIT: usize = 100_000;

/// The `max_tokens` of the secondary request.
pub const SECONDARY_MAX_TOKENS: u32 = 4096;

/// The instructions of the secondary request (written from scratch, C001-CON-07).
pub const INSTRUCTIONS: &str = "You answer a question about the content of one web page. Use \
only the page content given. Answer concisely; quote the page where it helps. If the page does \
not contain the answer, say so.";

/// The tool's description for the model, from its versioned file (C001-T-066).
pub fn description() -> &'static str {
    crate::descriptions::text("WebFetch")
}

/// The tool's input schema (C001-IF-013).
#[must_use]
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "required": ["url", "prompt"],
        "properties": {
            "url": {"type": "string", "format": "uri"},
            "prompt": {"type": "string", "minLength": 1}
        },
        "additionalProperties": false
    })
}

/// The WebFetch tool of one session.
#[derive(Clone)]
pub struct WebFetchTool {
    fetch: FetchConfig,
    client: Arc<dyn ModelClient>,
    model: String,
    cache: Arc<Mutex<HashMap<String, (tokio::time::Instant, String)>>>,
    ledger: Option<Arc<SecondaryLedger>>,
}

impl std::fmt::Debug for WebFetchTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebFetchTool")
            .field("model", &self.model)
            .finish_non_exhaustive()
    }
}

impl WebFetchTool {
    /// The tool: page requests by `fetch`, secondary requests by `client` with `model` (the
    /// model table's `haiku` alias resolved).
    #[must_use]
    pub fn new(fetch: FetchConfig, client: Arc<dyn ModelClient>, model: impl Into<String>) -> Self {
        Self {
            fetch,
            client,
            model: model.into(),
            cache: Arc::default(),
            ledger: None,
        }
    }

    /// Reports the usage of each secondary request to the session's ledger (C001-REQ-0627).
    #[must_use]
    pub fn with_ledger(mut self, ledger: Arc<SecondaryLedger>) -> Self {
        self.ledger = Some(ledger);
        self
    }
}

impl ToolHandler for WebFetchTool {
    fn name(&self) -> &str {
        "WebFetch"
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

pub use super::headers::is_text;

/// The body of an accepted page as text, decoded by byte-order mark, declared charset or UTF-8
/// (C001-T-123; the fetch layer already capped it at 10 MiB).
#[must_use]
pub fn read_body(page: &Page) -> String {
    super::body::decode(&page.body, page.header("content-type"))
}

impl WebFetchTool {
    async fn run(&self, input: &Value, ctx: &CallContext) -> CallOutput {
        let url = input["url"].as_str().unwrap_or_default();
        let prompt = input["prompt"].as_str().unwrap_or_default();
        let content = match self.cached(url) {
            Some(content) => content,
            None => match self.retrieve(url).await {
                Ok(Retrieved::Content(content)) => {
                    self.cache
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .insert(
                            url.to_owned(),
                            (tokio::time::Instant::now(), content.clone()),
                        );
                    content
                }
                Ok(Retrieved::Redirect(to)) => {
                    return output(
                        format!("Redirected to {to}; fetch it with a new WebFetch call."),
                        None,
                    );
                }
                Err(out) => return out,
            },
        };
        let page: String = content.chars().take(PAGE_LIMIT).collect();
        self.answer(prompt, &page, ctx).await
    }

    fn cached(&self, url: &str) -> Option<String> {
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        match cache.get(url) {
            Some((at, content)) if at.elapsed() < CACHE_TTL => Some(content.clone()),
            Some(_) => {
                cache.remove(url);
                None
            }
            None => None,
        }
    }

    async fn retrieve(&self, url: &str) -> Result<Retrieved, CallOutput> {
        let page = match fetch(url, &self.fetch).await {
            Ok(Fetched::Page(page)) => page,
            Ok(Fetched::Redirected(to)) => return Ok(Retrieved::Redirect(to)),
            Err(FetchError::Rejected(text)) => {
                return Err(output(text, Some(ToolErrorKind::UrlRejected)));
            }
            Err(FetchError::Refused(kind, text)) => return Err(output(text, Some(kind))),
            Err(FetchError::Network(text)) => {
                // A URL in the cause shows its user info as `***@` (ERR-TOOL-020; errors.md "URLs
                // in texts", rule 2).
                let text = oxigent_model::url_mask::mask_urls(&text);
                let text = if text.starts_with("Fetch failed") {
                    text
                } else {
                    format!("Fetch failed: {text}")
                };
                return Err(output(text, Some(ToolErrorKind::NetworkFailure)));
            }
        };
        // The status, media type, coding and size were checked by the fetch layer; a body without
        // Content-Type is accepted only as UTF-8 without NUL (C001-REQ-0618).
        let media = page
            .header("content-type")
            .map(|v| super::headers::media_type(v).to_ascii_lowercase());
        if media.is_none() && (std::str::from_utf8(&page.body).is_err() || page.body.contains(&0)) {
            return Err(output(
                "No content type given and the content is not UTF-8 text.".to_owned(),
                Some(ToolErrorKind::UnsupportedMediaType),
            ));
        }
        let text = read_body(&page);
        if media.as_deref() == Some("text/html") {
            let converted =
                tokio::task::spawn_blocking(move || super::markdown::html_to_markdown(&text))
                    .await
                    .map_err(|e| output(e.to_string(), Some(ToolErrorKind::HandlerFailed)))?;
            return Ok(Retrieved::Content(converted));
        }
        Ok(Retrieved::Content(text))
    }

    /// The secondary request: the prompt and the page to the `haiku` model, its text answer.
    async fn answer(&self, prompt: &str, page: &str, ctx: &CallContext) -> CallOutput {
        let body = json!({
            "model": self.model,
            "max_tokens": SECONDARY_MAX_TOKENS,
            "stream": true,
            "system": INSTRUCTIONS,
            "messages": [{
                "role": "user",
                "content": [{"type": "text", "text": format!("{prompt}\n\n<page>\n{page}\n</page>")}]
            }]
        });
        let failed = |e: &ModelFailure| {
            let status = match e {
                ModelFailure::Status { status, .. } => format!(" (HTTP {status})"),
                _ => String::new(),
            };
            output(
                oxigent_model::url_mask::mask_urls(&format!(
                    "The secondary request for the page failed{status}: {e:?}"
                )),
                Some(ToolErrorKind::NetworkFailure),
            )
        };
        let mut stream = match self
            .client
            .send(ModelRequest::new(body), ctx.cancel.clone())
            .await
        {
            Ok(stream) => stream,
            Err(e) => return failed(&e),
        };
        let mut text = String::new();
        let mut usage = ResponseUsage::default();
        let mut failure = None;
        while let Some(event) = stream.next().await {
            match event {
                Ok(e) => {
                    usage.observe(&e);
                    if e.data["type"] == "content_block_delta"
                        && e.data["delta"]["type"] == "text_delta"
                    {
                        text.push_str(e.data["delta"]["text"].as_str().unwrap_or_default());
                    }
                }
                Err(e) => {
                    failure = Some(e);
                    break;
                }
            }
        }
        if let Some(ledger) = &self.ledger {
            // C001-REQ-0232 (D-061): priced by the model the request was sent to.
            usage.model = Some(self.model.clone());
            ledger.push(usage);
        }
        match failure {
            Some(e) => failed(&e),
            None => output(text, None),
        }
    }
}

enum Retrieved {
    Content(String),
    Redirect(String),
}
