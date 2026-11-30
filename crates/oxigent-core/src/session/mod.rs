//! The session task (C001-COMP-003; C001-T-019).
//!
//! One tokio task per session owns the session state and runs turns one after another
//! (C001-REQ-0111 to C001-REQ-0113). It receives commands on a bounded channel and delivers every
//! message on one ordered, bounded output channel: the init message first (C001-REQ-0119), then
//! each turn's messages, each turn ending with exactly one result message (C001-REQ-0127). A
//! one-shot query's stream ends after its result (C001-REQ-0103). No blocking I/O runs on the
//! task. C001-T-022 and C001-T-023 add tool rounds; C001-T-029 limits and budget; C001-T-030
//! interrupt and cancel.

pub mod assemble;
pub mod fallback;
pub mod init;
pub mod result;
pub mod turn;
pub mod turn_state;

use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use futures_core::Stream;
use futures_util::StreamExt;
use oxigent_model::policy::RetryPolicy;
use oxigent_model::request::{RequestParts, Thinking, assemble as assemble_request};
use oxigent_model::retry::{FinalFailure, RetryItem, default_jitter, send_with_retry};
use oxigent_model::seam::{ModelClient, ModelFailure};
use oxigent_model::table::{Effort, ModelTable};
use oxigent_model::usage::UsageAccumulator;
use oxigent_protocol::{
    ApiAssistantMessage, ApiRetryMessage, ApiUserMessage, AssistantMessage, ContentBlock,
    DiagnosticCode, DiagnosticLevel, Message, MessageId, SessionId, StopReason, StreamEventMessage,
    SystemMessage, TerminalReason, ToolResultBlock, UserContentBlock, UserMessage,
};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::diagnostics::Diagnostics;
use crate::permission::gate::PermissionGate;
use crate::tools::dispatch::{DispatchTool, Dispatcher};
use assemble::Assembler;
use fallback::Fallbacks;
use init::{InitFacts, init_message};
use result::{TurnOutcome, TurnStats, build_result};
use turn::Next;
use turn_state::{TurnEvent, TurnState};

/// Capacity of the output channel: the runtime waits when the application reads slowly.
pub const OUTPUT_CAPACITY: usize = 64;
/// Capacity of the command channel.
pub const COMMAND_CAPACITY: usize = 16;

/// What a session is started with.
#[derive(Clone)]
pub struct SessionSpec {
    /// The session ID.
    pub session_id: SessionId,
    /// The facts of the init message (model already resolved).
    pub init: InitFacts,
    /// The system prompt snapshot (C001-REQ-1105).
    pub system_prompt: String,
    /// The thinking option.
    pub thinking: Option<Thinking>,
    /// The effort option.
    pub effort: Option<Effort>,
    /// The retry policy.
    pub retry: RetryPolicy,
    /// The diagnostics dispatcher.
    pub diagnostics: Diagnostics,
    /// The model table.
    pub table: &'static ModelTable,
    /// The tool definitions sent with every request, in request order (C001-IF-012 §1).
    pub tool_definitions: Vec<Value>,
    /// The tools the dispatcher runs.
    pub tools: Vec<DispatchTool>,
    /// The permission gate of dispatch (C001-T-022; the engine from C001-T-043).
    pub gate: Arc<dyn PermissionGate>,
    /// Whether raw stream events are forwarded as stream-event messages (C001-REQ-0123; off by
    /// default, C001-REQ-0126).
    pub partial_messages: bool,
    /// The fallback models, resolved and validated (`fallback::validate`, C001-REQ-0213).
    pub fallback_models: Vec<String>,
}

impl std::fmt::Debug for SessionSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionSpec")
            .field("session_id", &self.session_id)
            .field("init", &self.init)
            .field("tools", &self.tool_definitions.len())
            .finish_non_exhaustive()
    }
}

/// The session was closed: `send` after `close`, or the task has ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionClosed;

impl std::fmt::Display for SessionClosed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the session is closed")
    }
}

impl std::error::Error for SessionClosed {}

enum Command {
    Send {
        content: Vec<Value>,
        id: MessageId,
        reply: oneshot::Sender<MessageId>,
    },
    Close,
}

/// Sends commands to a session task. Clones address the same session.
#[derive(Debug, Clone)]
pub struct SessionHandle {
    commands: mpsc::Sender<Command>,
    session_id: SessionId,
}

impl std::fmt::Debug for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Send { .. } => f.write_str("Send"),
            Self::Close => f.write_str("Close"),
        }
    }
}

impl SessionHandle {
    /// The session's ID.
    #[must_use]
    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    /// Sends a user message with one text block; returns its message ID.
    ///
    /// # Errors
    ///
    /// [`SessionClosed`] when the session task has ended.
    pub async fn send(&self, text: impl Into<String>) -> Result<MessageId, SessionClosed> {
        self.send_content(vec![json!({"type": "text", "text": text.into()})])
            .await
    }

    /// Sends a user message with these Messages API content blocks.
    ///
    /// # Errors
    ///
    /// [`SessionClosed`] when the session task has ended.
    pub async fn send_content(&self, content: Vec<Value>) -> Result<MessageId, SessionClosed> {
        self.send_with_id(MessageId::new_random(), content).await
    }

    /// Sends a user message whose ID the caller chose (listed in the result,
    /// C001-REQ-0114).
    ///
    /// # Errors
    ///
    /// [`SessionClosed`] when the session task has ended.
    pub async fn send_with_id(
        &self,
        id: MessageId,
        content: Vec<Value>,
    ) -> Result<MessageId, SessionClosed> {
        let (reply, answer) = oneshot::channel();
        self.commands
            .send(Command::Send { content, id, reply })
            .await
            .map_err(|_| SessionClosed)?;
        answer.await.map_err(|_| SessionClosed)
    }

    /// Completes when the session task has ended.
    pub async fn closed(&self) {
        self.commands.closed().await;
    }

    /// Asks the session to end after the running turn; the stream then ends.
    pub async fn close(&self) {
        let _ = self.commands.send(Command::Close).await;
    }
}

/// The ordered messages of a session.
#[derive(Debug)]
pub struct MessageStream {
    messages: mpsc::Receiver<Message>,
}

impl Stream for MessageStream {
    type Item = Message;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Message>> {
        self.messages.poll_recv(cx)
    }
}

/// Starts a session that takes user messages through its handle (a `Client` session).
#[must_use]
pub fn start_client(
    spec: SessionSpec,
    client: Arc<dyn ModelClient>,
) -> (SessionHandle, MessageStream) {
    let (commands, receiver) = mpsc::channel(COMMAND_CAPACITY);
    let (output, messages) = mpsc::channel(OUTPUT_CAPACITY);
    let handle = SessionHandle {
        commands,
        session_id: spec.session_id,
    };
    tokio::spawn(run(spec, client, Some(receiver), None, output));
    (handle, MessageStream { messages })
}

/// Starts a one-shot query: one turn for `prompt`; the stream ends after its result.
#[must_use]
pub fn start_query(
    spec: SessionSpec,
    client: Arc<dyn ModelClient>,
    prompt: Vec<Value>,
) -> MessageStream {
    start_query_with_id(spec, client, prompt, MessageId::new_random())
}

/// As [`start_query`], with the prompt's message ID chosen by the caller.
#[must_use]
pub fn start_query_with_id(
    spec: SessionSpec,
    client: Arc<dyn ModelClient>,
    prompt: Vec<Value>,
    id: MessageId,
) -> MessageStream {
    let (output, messages) = mpsc::channel(OUTPUT_CAPACITY);
    tokio::spawn(run(spec, client, None, Some((prompt, id)), output));
    MessageStream { messages }
}

struct Session {
    /// The model requests go to: the start model, then each fallback switched to.
    model: String,
    fallbacks: Fallbacks,
    spec: SessionSpec,
    client: Arc<dyn ModelClient>,
    output: mpsc::Sender<Message>,
    conversation: Vec<Value>,
    usage: UsageAccumulator,
    state: TurnState,
    cancel: CancellationToken,
}

/// The output channel is gone: the stream was dropped, which cancels the session.
struct StreamDropped;

async fn run(
    spec: SessionSpec,
    client: Arc<dyn ModelClient>,
    commands: Option<mpsc::Receiver<Command>>,
    prompt: Option<(Vec<Value>, MessageId)>,
    output: mpsc::Sender<Message>,
) {
    let mut session = Session {
        model: spec.init.model.clone(),
        fallbacks: Fallbacks::new(spec.fallback_models.clone()),
        client,
        output,
        conversation: Vec::new(),
        usage: UsageAccumulator::new(),
        state: TurnState::Idle,
        cancel: CancellationToken::new(),
        spec,
    };
    let init = init_message(session.spec.session_id, &session.spec.init);
    if session.emit(init).await.is_err() {
        return;
    }
    if let Some((prompt, id)) = prompt {
        let _ = session.turn(prompt, id).await;
        return;
    }
    let Some(mut commands) = commands else { return };
    while let Some(command) = commands.recv().await {
        match command {
            Command::Send { content, id, reply } => {
                let _ = reply.send(id);
                if session.turn(content, id).await.is_err() {
                    return;
                }
            }
            Command::Close => return,
        }
    }
}

impl Session {
    async fn emit(&self, message: Message) -> Result<(), StreamDropped> {
        self.output.send(message).await.map_err(|_| StreamDropped)
    }

    /// Moves the turn on; a forbidden transition becomes an internal error result.
    fn step(&mut self, event: TurnEvent) -> Result<(), String> {
        self.state = self.state.next(event).map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn turn(
        &mut self,
        content: Vec<Value>,
        message_id: MessageId,
    ) -> Result<(), StreamDropped> {
        let started = Instant::now();
        self.usage.start_turn();
        let mut stats = TurnStats {
            user_message_uuids: vec![message_id],
            ..TurnStats::default()
        };
        let outcome = match self
            .step(TurnEvent::Start)
            .and_then(|()| self.step(TurnEvent::SetupDone))
        {
            Err(internal) => TurnOutcome {
                terminal_reason: Some(TerminalReason::TurnSetupFailed),
                text: internal,
                stop_reason: None,
                api_error_status: None,
            },
            Ok(()) => {
                self.conversation
                    .push(json!({"role": "user", "content": content}));
                self.request(&mut stats).await?
            }
        };
        stats.duration = started.elapsed();
        stats.usage = self.usage.turn_usage();
        stats.model_usage = self.usage.model_usage().clone();
        stats.total_cost_usd = self.usage.total_cost_usd();
        if self.state != TurnState::Ending {
            // Reach Ending from wherever the turn stopped (setup failure included).
            self.state = TurnState::Ending;
        }
        let result = build_result(self.spec.session_id, &outcome, &stats);
        self.emit(Message::Result(result)).await?;
        let _ = self.step(TurnEvent::ResultEmitted);
        self.state = TurnState::Idle;
        Ok(())
    }

    /// The turn's request-response cycle (C001-T-023): requests until a stop reason ends the
    /// turn, running each response's tool calls in between.
    async fn request(&mut self, stats: &mut TurnStats) -> Result<TurnOutcome, StreamDropped> {
        let turn_cancel = self.cancel.child_token();
        let dispatcher = Dispatcher::new(
            self.spec.tools.clone(),
            Arc::clone(&self.spec.gate),
            self.spec.session_id,
            self.spec.init.cwd.clone(),
        );
        loop {
            let (assembler, failure) = self.one_request(stats, &turn_cancel).await?;
            if let Some(failure) = failure {
                // HTTP 529 after the last retry moves to the next fallback (C001-REQ-0215).
                if failure.is_overload_exhausted() && self.switch_model("persistent overload") {
                    let _ = self.step(TurnEvent::Resend);
                    continue;
                }
                self.append_response(&assembler);
                return self.api_failure(failure).await;
            }
            let stop_reason = assembler.stop_reason().cloned();
            // A refusal is resent to the next untried fallback, without its content (C001-REQ-0214).
            if stop_reason == Some(StopReason::Refusal) && self.switch_model("a refusal") {
                let _ = self.step(TurnEvent::Resend);
                continue;
            }
            self.append_response(&assembler);
            let calls = turn::tool_calls(assembler.raw_blocks());
            match turn::next_step(stop_reason.as_ref()) {
                Next::RunTools => {
                    let _ = self.step(TurnEvent::ToolUse);
                    let dispatched = dispatcher.dispatch(calls, &turn_cancel).await;
                    self.answer(&dispatched.results, false).await?;
                    if dispatched.interrupted {
                        let _ = self.step(TurnEvent::Interrupt);
                        return Ok(TurnOutcome {
                            terminal_reason: Some(TerminalReason::AbortedTools),
                            text: "the turn was interrupted by a permission decision".to_owned(),
                            stop_reason,
                            api_error_status: None,
                        });
                    }
                    let _ = self.step(TurnEvent::ToolsDone);
                }
                Next::Continue => {
                    let _ = self.step(TurnEvent::Resend);
                }
                Next::Complete => {
                    self.answer(&turn::unanswered(&calls), true).await?;
                    let _ = self.step(TurnEvent::RequestEnded);
                    return Ok(TurnOutcome {
                        terminal_reason: Some(TerminalReason::Completed),
                        text: assembler.text(),
                        stop_reason,
                        api_error_status: None,
                    });
                }
                Next::Fail(text) => {
                    self.answer(&turn::unanswered(&calls), true).await?;
                    let _ = self.step(TurnEvent::RequestEnded);
                    return Ok(TurnOutcome {
                        terminal_reason: None,
                        text,
                        stop_reason,
                        api_error_status: None,
                    });
                }
            }
        }
    }

    /// One model request with retries: emits its messages, accounts its usage and appends its
    /// content, unchanged, to the conversation.
    async fn one_request(
        &mut self,
        stats: &mut TurnStats,
        turn_cancel: &CancellationToken,
    ) -> Result<(Assembler, Option<FinalFailure>), StreamDropped> {
        let spec = &self.spec;
        let assembled = assemble_request(
            spec.table,
            &RequestParts {
                model: &self.model,
                system: &spec.system_prompt,
                tools: &spec.tool_definitions,
                messages: &self.conversation,
                thinking: spec.thinking,
                effort: spec.effort,
                ..RequestParts::default()
            },
        );
        for left_out in &assembled.left_out {
            spec.diagnostics.emit(
                DiagnosticLevel::Warning,
                Some(DiagnosticCode::ModelUnsupportedParameter),
                left_out.to_string(),
            );
        }
        let api_started = Instant::now();
        stats.num_turns += 1;
        let mut stream = send_with_retry(
            Arc::clone(&self.client),
            assembled.request,
            spec.retry,
            turn_cancel.child_token(),
            default_jitter(),
        );
        let mut assembler = Assembler::new(spec.session_id);
        let mut failure = None;
        // Whether a forwarded response still lacks its message_stop (partial messages only).
        let mut open_response = false;
        while let Some(item) = stream.next().await {
            match item {
                Ok(RetryItem::Event(event)) => {
                    let complete = assembler.push(&event);
                    // A complete assistant message goes before the event that stops its block
                    // (C001-REQ-0124).
                    if let Some(message) = complete {
                        self.emit(Message::Assistant(message)).await?;
                    }
                    if self.spec.partial_messages && event.event != "ping" {
                        open_response = match event.event.as_str() {
                            "message_start" => true,
                            "message_stop" => false,
                            _ => open_response,
                        };
                        self.emit_event(event.data).await?;
                    }
                }
                Ok(RetryItem::Retrying(notice)) => {
                    if std::mem::take(&mut open_response) {
                        self.emit_event(json!({"type": "message_stop"})).await?;
                    }
                    assembler = Assembler::new(self.spec.session_id);
                    let mut retry = ApiRetryMessage::new(
                        MessageId::new_random(),
                        self.spec.session_id,
                        notice.attempt,
                        notice.max_retries,
                        u64::try_from(notice.delay.as_millis()).unwrap_or(u64::MAX),
                        notice.category,
                    );
                    retry.error_status = notice.error_status;
                    self.emit(Message::System(SystemMessage::ApiRetry(retry)))
                        .await?;
                }
                Err(final_failure) => failure = Some(final_failure),
            }
        }
        if open_response {
            // A cut stream is closed with a synthetic message_stop (C001-REQ-0125).
            self.emit_event(json!({"type": "message_stop"})).await?;
        }
        stats.duration_api += api_started.elapsed();
        self.record_usage(&assembler);
        Ok((assembler, failure))
    }

    /// Appends a response's content to the conversation, unchanged: thinking signatures included
    /// (C001-REQ-0220, C001-REQ-0108).
    fn append_response(&mut self, assembler: &Assembler) {
        if !assembler.raw_blocks().is_empty() {
            self.conversation
                .push(json!({"role": "assistant", "content": assembler.raw_blocks()}));
        }
    }

    /// Moves the session to its next untried fallback model; false when none is left.
    fn switch_model(&mut self, why: &str) -> bool {
        let Some(next) = self.fallbacks.next_untried() else {
            return false;
        };
        self.spec.diagnostics.emit(
            DiagnosticLevel::Info,
            None,
            format!(
                "switching from model {} to fallback model {next} after {why}",
                self.model
            ),
        );
        self.model = next;
        true
    }

    /// A stream-event message carrying a raw event (C001-REQ-0123).
    async fn emit_event(&self, event: Value) -> Result<(), StreamDropped> {
        let message = StreamEventMessage::new(MessageId::new_random(), self.spec.session_id, event);
        self.emit(Message::StreamEvent(message)).await
    }

    /// Answers calls in one user message (C001-REQ-0105), on the stream and in the conversation.
    async fn answer(
        &mut self,
        results: &[ToolResultBlock],
        synthetic: bool,
    ) -> Result<(), StreamDropped> {
        if results.is_empty() {
            return Ok(());
        }
        let content: Vec<Value> = results.iter().map(turn::tool_result_json).collect();
        self.conversation
            .push(json!({"role": "user", "content": content}));
        let blocks = results
            .iter()
            .cloned()
            .map(UserContentBlock::ToolResult)
            .collect();
        let mut message = UserMessage::new(
            MessageId::new_random(),
            self.spec.session_id,
            ApiUserMessage::new(blocks),
        );
        message.is_synthetic = synthetic;
        self.emit(Message::User(message)).await
    }

    /// C001-REQ-0224, C001-REQ-0225: an assistant message with the error category, then a result
    /// of subtype success with `is_error` true and terminal reason `api_error`.
    async fn api_failure(&mut self, failure: FinalFailure) -> Result<TurnOutcome, StreamDropped> {
        let _ = self.step(TurnEvent::RequestEnded);
        let text = failure.to_string();
        let api = ApiAssistantMessage::new(
            "",
            self.model.clone(),
            vec![ContentBlock::Text { text: text.clone() }],
        );
        let mut message = AssistantMessage::new(MessageId::new_random(), self.spec.session_id, api);
        message.error = Some(failure.category.clone());
        self.emit(Message::Assistant(message)).await?;
        let status = match &failure.failure {
            ModelFailure::Status { status, .. } => Some(*status),
            _ => None,
        };
        Ok(TurnOutcome {
            terminal_reason: Some(TerminalReason::ApiError),
            text,
            stop_reason: None,
            api_error_status: status,
        })
    }

    fn record_usage(&mut self, assembler: &Assembler) {
        let usage = assembler.usage();
        let (Some(id), Some(model)) = (&usage.id, &usage.model) else {
            return;
        };
        let recorded = self.usage.record(self.spec.table, id, model, &usage.usage);
        if let Some(model) = recorded.unpriced_model {
            self.spec.diagnostics.emit(
                DiagnosticLevel::Warning,
                Some(DiagnosticCode::ModelPriceMissing),
                format!("no price for {model}; its cost counts as 0 USD"),
            );
        }
    }
}
