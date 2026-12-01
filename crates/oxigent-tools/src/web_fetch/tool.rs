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
use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::seam::{BoxFuture, ModelClient, ModelFailure, ModelRequest};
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

/// The tool's description for the model.
pub const DESCRIPTION: &str = "Fetches a web page by URL and answers a prompt about its content. \
HTML is converted to Markdown; the page is read by a small model that returns the answer. A \
redirect to another host is reported instead of followed: fetch the new URL with a new call.";

/// The tool's input schema (C001-IF-013).
#[must_use]
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "required": ["url", "prompt"],
        "properties": {
            "url": {"type": "string", "minLength": 1},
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
        }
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

/// Whether a media type (without parameters, lower case) is text (C001-REQ-0618).
#[must_use]
pub fn is_text(media_type: &str) -> bool {
    media_type.starts_with("text/")
        || matches!(
            media_type,
            "application/json" | "application/xml" | "application/xhtml+xml"
        )
        || media_type.ends_with("+json")
        || media_type.ends_with("+xml")
}

/// The body of an accepted page as text: UTF-8 with U+FFFD for invalid sequences. C001-T-123
/// replaces it with the bounded reader and the character decoding.
#[must_use]
pub fn read_body(page: &Page) -> String {
    String::from_utf8_lossy(&page.body).into_owned()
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
            Err(FetchError::Network(text)) => {
                let text = if text.starts_with("Fetch failed") {
                    text
                } else {
                    format!("Fetch failed: {text}")
                };
                return Err(output(text, Some(ToolErrorKind::NetworkFailure)));
            }
        };
        if page.status >= 400 {
            return Err(output(
                format!(
                    "Fetch failed: the page request for {url} returned HTTP {}.",
                    page.status
                ),
                Some(ToolErrorKind::HttpStatus),
            ));
        }
        let media = page.header("content-type").map(|v| {
            v.split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase()
        });
        match &media {
            Some(m) if !is_text(m) => {
                return Err(output(
                    format!("Fetch failed: the media type {m} is not text."),
                    Some(ToolErrorKind::UnsupportedMediaType),
                ));
            }
            None if std::str::from_utf8(&page.body).is_err() || page.body.contains(&0) => {
                return Err(output(
                    "Fetch failed: no media type was given and the body is not UTF-8 text."
                        .to_owned(),
                    Some(ToolErrorKind::UnsupportedMediaType),
                ));
            }
            _ => {}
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
                format!("The secondary request for the page failed{status}: {e:?}"),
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
        while let Some(event) = stream.next().await {
            match event {
                Ok(e) => {
                    if e.data["type"] == "content_block_delta"
                        && e.data["delta"]["type"] == "text_delta"
                    {
                        text.push_str(e.data["delta"]["text"].as_str().unwrap_or_default());
                    }
                }
                Err(e) => return failed(&e),
            }
        }
        output(text, None)
    }
}

enum Retrieved {
    Content(String),
    Redirect(String),
}
