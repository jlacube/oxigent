//! Custom tools (C001-IF-001 §7, C001-REQ-0301 to C001-REQ-0311; C001-T-020).
//!
//! Name rule and schema dialect: C001-IF-012 §2, checked when the options are built. No
//! validator type appears in any public signature.

use std::fmt;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;

use oxigent_protocol::SessionId;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

/// A boxed, sendable future.
pub type BoxFuture<'a, T> = Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

/// A custom tool (C001-REQ-0301).
pub trait Tool: Send + Sync + 'static {
    /// The tool name: `^[a-zA-Z0-9_-]{1,64}$`, unique, not a built-in name (C001-REQ-0302).
    fn name(&self) -> &str;
    /// The description sent to the model.
    fn description(&self) -> &str;
    /// The input schema: JSON Schema 2020-12 or draft-07, top-level `type: "object"`
    /// (C001-REQ-0303).
    fn input_schema(&self) -> &Value;
    /// Scheduled concurrently with neighbouring read-only calls (C001-REQ-0320).
    fn read_only(&self) -> bool {
        false
    }
    /// Runs on its own tokio task; a panic becomes an error result (C001-REQ-0308).
    fn call(&self, input: Value, ctx: ToolContext) -> BoxFuture<'_, Result<ToolOutput, ToolError>>;
}

type Handler = Arc<
    dyn Fn(Value, ToolContext) -> BoxFuture<'static, Result<ToolOutput, ToolError>> + Send + Sync,
>;

/// A closure-based custom tool, built by [`tool`].
pub struct FnTool {
    name: String,
    description: String,
    input_schema: Value,
    read_only: bool,
    handler: Handler,
}

impl fmt::Debug for FnTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FnTool")
            .field("name", &self.name)
            .field("read_only", &self.read_only)
            .finish_non_exhaustive()
    }
}

/// A closure-based custom tool; relies only on stable `Fn -> impl Future + Send` (C001-AS-03).
///
/// # Examples
///
/// ```
/// use oxigent::{tool, Tool, ToolOutput};
/// use serde_json::json;
///
/// let echo = tool(
///     "echo",
///     "Echo the text back",
///     json!({"type": "object", "properties": {"text": {"type": "string"}}}),
///     |input, _ctx| async move {
///         Ok(ToolOutput::text(input["text"].as_str().unwrap_or_default()))
///     },
/// )
/// .read_only(true);
/// assert_eq!(echo.name(), "echo");
/// // The inherent `read_only(bool)` builder shadows the trait method of the same name.
/// assert!(Tool::read_only(&echo));
/// ```
pub fn tool<F, Fut>(
    name: impl Into<String>,
    description: impl Into<String>,
    input_schema: Value,
    handler: F,
) -> FnTool
where
    F: Fn(Value, ToolContext) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<ToolOutput, ToolError>> + Send + 'static,
{
    FnTool {
        name: name.into(),
        description: description.into(),
        input_schema,
        read_only: false,
        handler: Arc::new(move |input, ctx| Box::pin(handler(input, ctx))),
    }
}

impl FnTool {
    /// Declares the tool read-only (C001-REQ-0320).
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }
}

impl Tool for FnTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn input_schema(&self) -> &Value {
        &self.input_schema
    }

    fn read_only(&self) -> bool {
        self.read_only
    }

    fn call(&self, input: Value, ctx: ToolContext) -> BoxFuture<'_, Result<ToolOutput, ToolError>> {
        (self.handler)(input, ctx)
    }
}

/// A handler result (C001-REQ-0306): text and image blocks in order, and whether it is an error
/// result.
///
/// # Examples
///
/// ```
/// use oxigent::{ToolContent, ToolOutput};
///
/// let output = ToolOutput::text("found 2").with_image("image/png", "iVBORw0KGgo=");
/// assert_eq!(output.content.len(), 2);
/// assert!(!output.is_error);
/// assert!(ToolOutput::error("not found").is_error);
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ToolOutput {
    /// The blocks, in order.
    pub content: Vec<ToolContent>,
    /// Whether the result reports an error.
    pub is_error: bool,
}

impl ToolOutput {
    /// A result with one text block.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            content: vec![ToolContent::Text(text.into())],
            is_error: false,
        }
    }

    /// An error result with one text block.
    #[must_use]
    pub fn error(text: impl Into<String>) -> Self {
        Self {
            content: vec![ToolContent::Text(text.into())],
            is_error: true,
        }
    }

    /// Appends a text block.
    #[must_use]
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.content.push(ToolContent::Text(text.into()));
        self
    }

    /// Appends an image block.
    #[must_use]
    pub fn with_image(
        mut self,
        media_type: impl Into<String>,
        base64_data: impl Into<String>,
    ) -> Self {
        self.content.push(ToolContent::Image {
            media_type: media_type.into(),
            base64_data: base64_data.into(),
        });
        self
    }
}

/// One block of a tool result.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ToolContent {
    /// A text block.
    Text(String),
    /// A base64 image block.
    Image {
        /// The media type, such as `image/png`.
        media_type: String,
        /// The base64 data.
        base64_data: String,
    },
}

/// A handler error; its `Display` text becomes the error result (C001-REQ-0307).
///
/// It does not implement `std::error::Error`, so that any error converts with `?`.
///
/// # Examples
///
/// ```
/// use oxigent::ToolError;
///
/// fn parse(text: &str) -> Result<u32, ToolError> {
///     Ok(text.parse::<u32>()?)
/// }
/// assert_eq!(parse("x").unwrap_err().to_string(), "invalid digit found in string");
/// assert_eq!(ToolError::new("no such order").to_string(), "no such order");
/// ```
#[derive(Debug)]
pub struct ToolError {
    message: String,
}

impl ToolError {
    /// An error with this text.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl<E: std::error::Error + Send + Sync + 'static> From<E> for ToolError {
    fn from(e: E) -> Self {
        Self::new(e.to_string())
    }
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// The per-call context; carries the cancellation signal (C001-REQ-0311).
#[derive(Clone, Debug)]
pub struct ToolContext {
    tool_use_id: String,
    session_id: SessionId,
    cwd: PathBuf,
    cancel: CancellationToken,
}

impl ToolContext {
    /// The context the runtime builds for one call.
    #[allow(dead_code)] // Used by the dispatch of C001-T-022.
    pub(crate) fn new(
        tool_use_id: String,
        session_id: SessionId,
        cwd: PathBuf,
        cancel: CancellationToken,
    ) -> Self {
        Self {
            tool_use_id,
            session_id,
            cwd,
            cancel,
        }
    }

    /// A context for tests of tool handlers outside a session, with a handle that cancels it.
    /// Not part of the stable API.
    #[doc(hidden)]
    #[must_use]
    pub fn for_testing(
        tool_use_id: impl Into<String>,
        session_id: SessionId,
        cwd: impl Into<PathBuf>,
    ) -> (Self, ToolCancelHandle) {
        let cancel = CancellationToken::new();
        let handle = ToolCancelHandle(cancel.clone());
        (
            Self::new(tool_use_id.into(), session_id, cwd.into(), cancel),
            handle,
        )
    }

    /// The ID of the `tool_use` block being answered.
    #[must_use]
    pub fn tool_use_id(&self) -> &str {
        &self.tool_use_id
    }

    /// The session.
    #[must_use]
    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    /// The session's working directory.
    #[must_use]
    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    /// Whether the call was interrupted, cancelled or its session dropped.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancel.is_cancelled()
    }

    /// Completes when the call is interrupted, cancelled or its session dropped.
    pub fn cancelled(&self) -> impl std::future::Future<Output = ()> + Send + '_ {
        self.cancel.cancelled()
    }
}

/// Cancels a [`ToolContext`] made by `ToolContext::for_testing`. Not part of the stable API.
#[doc(hidden)]
#[derive(Clone, Debug)]
pub struct ToolCancelHandle(CancellationToken);

impl ToolCancelHandle {
    /// Cancels the context, as an interrupt would.
    pub fn cancel(&self) {
        self.0.cancel();
    }
}

/// The built-in tools (C001-REQ-0317).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BuiltinTool {
    /// `Read`.
    Read,
    /// `Write`.
    Write,
    /// `Edit`.
    Edit,
    /// `Glob`.
    Glob,
    /// `Grep`.
    Grep,
    /// `Bash`.
    Bash,
    /// `WebFetch`.
    WebFetch,
    /// `WebSearch`.
    WebSearch,
}

impl BuiltinTool {
    /// Every built-in tool, in the order of C001-REQ-0317.
    pub const ALL: [BuiltinTool; 8] = [
        BuiltinTool::Read,
        BuiltinTool::Write,
        BuiltinTool::Edit,
        BuiltinTool::Glob,
        BuiltinTool::Grep,
        BuiltinTool::Bash,
        BuiltinTool::WebFetch,
        BuiltinTool::WebSearch,
    ];

    /// The tool's name in requests and rules.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent::BuiltinTool;
    ///
    /// assert_eq!(BuiltinTool::WebFetch.name(), "WebFetch");
    /// ```
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Read => "Read",
            Self::Write => "Write",
            Self::Edit => "Edit",
            Self::Glob => "Glob",
            Self::Grep => "Grep",
            Self::Bash => "Bash",
            Self::WebFetch => "WebFetch",
            Self::WebSearch => "WebSearch",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn tool_closure_tool_runs_with_its_context() {
        let echo = tool(
            "echo",
            "Echo",
            json!({"type": "object"}),
            |input, ctx: ToolContext| async move {
                if ctx.is_cancelled() {
                    return Err(ToolError::new("cancelled"));
                }
                Ok(ToolOutput::text(format!(
                    "{} {}",
                    ctx.tool_use_id(),
                    input["t"].as_str().unwrap_or_default()
                )))
            },
        );
        assert!(!Tool::read_only(&echo));
        let cancel = CancellationToken::new();
        let ctx = ToolContext::new(
            "toolu_1".into(),
            SessionId::new_random(),
            PathBuf::from("/w"),
            cancel.clone(),
        );
        assert_eq!(ctx.cwd(), Path::new("/w"));
        let output = echo
            .call(json!({"t": "hi"}), ctx.clone())
            .await
            .expect("runs");
        assert_eq!(output, ToolOutput::text("toolu_1 hi"));
        cancel.cancel();
        ctx.cancelled().await;
        assert_eq!(
            echo.call(json!({}), ctx).await.unwrap_err().to_string(),
            "cancelled"
        );
    }

    #[test]
    fn tool_builtin_names_match_the_core_list() {
        let names: Vec<&str> = BuiltinTool::ALL.iter().map(|t| t.name()).collect();
        assert_eq!(names, oxigent_core::tools::registry::BUILTIN_NAMES);
    }

    #[test]
    fn tool_context_and_tool_are_send_sync() {
        fn send_sync<T: Send + Sync + 'static>() {}
        send_sync::<ToolContext>();
        send_sync::<FnTool>();
        send_sync::<ToolOutput>();
    }
}
