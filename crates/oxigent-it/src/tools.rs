//! Test tools (C001-T-021): controllable doubles built on the public `Tool` trait, for the
//! interrupt, concurrency and NFR-002 tests of CAP-01, CAP-03 and CAP-07.
//!
//! - [`DelayedTool`] blocks until released or cancelled, and reports when it started.
//! - [`PanickingTool`] panics (C001-REQ-0308).
//! - [`FailingTool`] returns a handler error or an error result (C001-REQ-0307).
//! - [`CancellationProbe`] waits for cancellation and records that it saw it (C001-REQ-0311).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use oxigent::{BoxFuture, Tool, ToolContext, ToolError, ToolOutput};
use serde_json::{Value, json};
use tokio::sync::watch;

fn object_schema() -> Value {
    json!({"type": "object"})
}

#[derive(Debug)]
struct DelayState {
    started: watch::Sender<usize>,
    released: watch::Sender<bool>,
    cancelled: AtomicUsize,
}

/// A tool whose calls block until [`DelayHandle::release`] or until the call is cancelled.
#[derive(Debug, Clone)]
pub struct DelayedTool {
    name: String,
    read_only: bool,
    schema: Value,
    state: Arc<DelayState>,
}

/// Controls and observes a [`DelayedTool`].
#[derive(Debug, Clone)]
pub struct DelayHandle {
    state: Arc<DelayState>,
}

impl DelayedTool {
    /// A mutating delayed tool named `name`, and its handle.
    #[must_use]
    pub fn new(name: &str) -> (Self, DelayHandle) {
        let state = Arc::new(DelayState {
            started: watch::channel(0).0,
            released: watch::channel(false).0,
            cancelled: AtomicUsize::new(0),
        });
        (
            Self {
                name: name.to_owned(),
                read_only: false,
                schema: object_schema(),
                state: Arc::clone(&state),
            },
            DelayHandle { state },
        )
    }

    /// Declares the tool read-only.
    #[must_use]
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }
}

impl DelayHandle {
    /// Waits until at least `n` calls have started.
    pub async fn started(&self, n: usize) {
        let mut receiver = self.state.started.subscribe();
        let _ = receiver.wait_for(|count| *count >= n).await;
    }

    /// How many calls have started.
    #[must_use]
    pub fn calls(&self) -> usize {
        *self.state.started.borrow()
    }

    /// Releases every waiting and later call.
    pub fn release(&self) {
        self.state.released.send_replace(true);
    }

    /// How many calls ended by cancellation.
    #[must_use]
    pub fn cancelled(&self) -> usize {
        self.state.cancelled.load(Ordering::SeqCst)
    }
}

impl Tool for DelayedTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        "Blocks until the test releases it"
    }

    fn input_schema(&self) -> &Value {
        &self.schema
    }

    fn read_only(&self) -> bool {
        self.read_only
    }

    fn call(
        &self,
        _input: Value,
        ctx: ToolContext,
    ) -> BoxFuture<'_, Result<ToolOutput, ToolError>> {
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            let mut released = state.released.subscribe();
            state.started.send_modify(|count| *count += 1);
            tokio::select! {
                _ = released.wait_for(|r| *r) => Ok(ToolOutput::text("released")),
                () = ctx.cancelled() => {
                    state.cancelled.fetch_add(1, Ordering::SeqCst);
                    Err(ToolError::new("cancelled"))
                }
            }
        })
    }
}

/// A tool whose handler panics with `message`.
#[derive(Debug, Clone)]
pub struct PanickingTool {
    name: String,
    message: String,
    schema: Value,
}

impl PanickingTool {
    /// A tool named `name` that panics with `message`.
    #[must_use]
    pub fn new(name: &str, message: &str) -> Self {
        Self {
            name: name.to_owned(),
            message: message.to_owned(),
            schema: object_schema(),
        }
    }
}

impl Tool for PanickingTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        "Panics"
    }

    fn input_schema(&self) -> &Value {
        &self.schema
    }

    fn call(
        &self,
        _input: Value,
        _ctx: ToolContext,
    ) -> BoxFuture<'_, Result<ToolOutput, ToolError>> {
        let message = self.message.clone();
        Box::pin(async move { panic!("{message}") })
    }
}

/// How a [`FailingTool`] fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The handler returns `Err(ToolError)`.
    HandlerError,
    /// The handler returns an output marked as an error.
    ErrorResult,
}

/// A tool that fails with `message`.
#[derive(Debug, Clone)]
pub struct FailingTool {
    name: String,
    message: String,
    failure: Failure,
    schema: Value,
}

impl FailingTool {
    /// A tool named `name` that fails with `message` in the way of `failure`.
    #[must_use]
    pub fn new(name: &str, message: &str, failure: Failure) -> Self {
        Self {
            name: name.to_owned(),
            message: message.to_owned(),
            failure,
            schema: object_schema(),
        }
    }
}

impl Tool for FailingTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        "Fails"
    }

    fn input_schema(&self) -> &Value {
        &self.schema
    }

    fn call(
        &self,
        _input: Value,
        _ctx: ToolContext,
    ) -> BoxFuture<'_, Result<ToolOutput, ToolError>> {
        let message = self.message.clone();
        let failure = self.failure;
        Box::pin(async move {
            match failure {
                Failure::HandlerError => Err(ToolError::new(message)),
                Failure::ErrorResult => Ok(ToolOutput::error(message)),
            }
        })
    }
}

/// A tool that waits for its call's cancellation signal and records that it saw it.
#[derive(Debug, Clone)]
pub struct CancellationProbe {
    name: String,
    observed: Arc<AtomicBool>,
    schema: Value,
}

impl CancellationProbe {
    /// A probe named `name`.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            observed: Arc::new(AtomicBool::new(false)),
            schema: object_schema(),
        }
    }

    /// Whether a call saw its cancellation signal.
    #[must_use]
    pub fn observed(&self) -> bool {
        self.observed.load(Ordering::SeqCst)
    }
}

impl Tool for CancellationProbe {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        "Waits for cancellation"
    }

    fn input_schema(&self) -> &Value {
        &self.schema
    }

    fn call(
        &self,
        _input: Value,
        ctx: ToolContext,
    ) -> BoxFuture<'_, Result<ToolOutput, ToolError>> {
        let observed = Arc::clone(&self.observed);
        Box::pin(async move {
            ctx.cancelled().await;
            observed.store(true, Ordering::SeqCst);
            Err(ToolError::new("observed cancellation"))
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use oxigent::SessionId;

    use super::*;

    fn ctx() -> (ToolContext, oxigent::ToolCancelHandle) {
        ToolContext::for_testing("toolu_test", SessionId::new_random(), "/work")
    }

    #[tokio::test]
    async fn tools_delayed_tool_blocks_until_released() {
        let (tool, handle) = DelayedTool::new("slow");
        let (ctx, _) = ctx();
        let call = tokio::spawn({
            let tool = tool.clone();
            async move { tool.call(json!({}), ctx).await }
        });
        handle.started(1).await;
        assert_eq!(handle.calls(), 1);
        assert!(!call.is_finished());
        handle.release();
        let output = call.await.expect("joins").expect("ok");
        assert_eq!(output, ToolOutput::text("released"));
        assert_eq!(handle.cancelled(), 0);
        assert!(!Tool::read_only(&tool));
        assert!(Tool::read_only(&tool.read_only()));
    }

    #[tokio::test]
    async fn tools_delayed_tool_ends_on_cancellation() {
        let (tool, handle) = DelayedTool::new("slow");
        let (ctx, cancel) = ctx();
        let call = tokio::spawn(async move { tool.call(json!({}), ctx).await });
        handle.started(1).await;
        cancel.cancel();
        let error = call.await.expect("joins").expect_err("cancelled");
        assert_eq!(error.to_string(), "cancelled");
        assert_eq!(handle.cancelled(), 1);
    }

    #[tokio::test]
    async fn tools_panicking_tool_panics_on_its_task() {
        let tool = PanickingTool::new("boom", "kaboom");
        let (ctx, _) = ctx();
        let joined = tokio::spawn(async move { tool.call(json!({}), ctx).await }).await;
        let panic = joined.expect_err("panicked").into_panic();
        assert_eq!(
            panic.downcast_ref::<String>().map(String::as_str),
            Some("kaboom")
        );
    }

    #[tokio::test]
    async fn tools_failing_tool_both_modes() {
        let (ctx, _) = ctx();
        let handler = FailingTool::new("f", "disk full", Failure::HandlerError);
        assert_eq!(
            handler
                .call(json!({}), ctx.clone())
                .await
                .expect_err("err")
                .to_string(),
            "disk full"
        );
        let result = FailingTool::new("f", "not found", Failure::ErrorResult);
        assert_eq!(
            result.call(json!({}), ctx).await.expect("ok"),
            ToolOutput::error("not found")
        );
    }

    #[tokio::test]
    async fn tools_cancellation_probe_records_the_signal() {
        let probe = CancellationProbe::new("probe");
        let (ctx, cancel) = ctx();
        let call = tokio::spawn({
            let probe = probe.clone();
            async move { probe.call(json!({}), ctx).await }
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(!probe.observed());
        cancel.cancel();
        assert!(call.await.expect("joins").is_err());
        assert!(probe.observed());
    }
}
