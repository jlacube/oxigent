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
pub mod init;
pub mod result;
pub mod turn_state;

use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use futures_core::Stream;
use futures_util::StreamExt;
use oxigent_model::policy::RetryPolicy;
use oxigent_model::request::{RequestParts, Thinking, assemble as assemble_request};
use oxigent_model::retry::{RetryItem, default_jitter, send_with_retry};
use oxigent_model::seam::ModelClient;
use oxigent_model::table::{Effort, ModelTable};
use oxigent_model::usage::UsageAccumulator;
use oxigent_protocol::{
    ApiAssistantMessage, ApiRetryMessage, AssistantMessage, ContentBlock, DiagnosticCode,
    DiagnosticLevel, Message, MessageId, SessionId, StopReason, SystemMessage, TerminalReason,
};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::diagnostics::Diagnostics;
use assemble::Assembler;
use init::{InitFacts, init_message};
use result::{TurnOutcome, TurnStats, build_result};
use turn_state::{TurnEvent, TurnState};

/// Capacity of the output channel: the runtime waits when the application reads slowly.
pub const OUTPUT_CAPACITY: usize = 64;
/// Capacity of the command channel.
pub const COMMAND_CAPACITY: usize = 16;

/// What a session is started with.
#[derive(Debug, Clone)]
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
        let (reply, answer) = oneshot::channel();
        self.commands
            .send(Command::Send { content, reply })
            .await
            .map_err(|_| SessionClosed)?;
        answer.await.map_err(|_| SessionClosed)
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
    let (output, messages) = mpsc::channel(OUTPUT_CAPACITY);
    tokio::spawn(run(spec, client, None, Some(prompt), output));
    MessageStream { messages }
}

struct Session {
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
    prompt: Option<Vec<Value>>,
    output: mpsc::Sender<Message>,
) {
    let mut session = Session {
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
    if let Some(prompt) = prompt {
        let _ = session.turn(prompt, MessageId::new_random()).await;
        return;
    }
    let Some(mut commands) = commands else { return };
    while let Some(command) = commands.recv().await {
        match command {
            Command::Send { content, reply } => {
                let id = MessageId::new_random();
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

    async fn request(&mut self, stats: &mut TurnStats) -> Result<TurnOutcome, StreamDropped> {
        let spec = &self.spec;
        let model = spec.init.model.clone();
        let assembled = assemble_request(
            spec.table,
            &RequestParts {
                model: &model,
                system: &spec.system_prompt,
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
            self.cancel.child_token(),
            default_jitter(),
        );
        let mut assembler = Assembler::new(spec.session_id);
        let mut failure = None;
        while let Some(item) = stream.next().await {
            match item {
                Ok(RetryItem::Event(event)) => {
                    if let Some(message) = assembler.push(&event) {
                        self.emit(Message::Assistant(message)).await?;
                    }
                }
                Ok(RetryItem::Retrying(notice)) => {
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
        stats.duration_api += api_started.elapsed();
        self.record_usage(&assembler);
        if !assembler.blocks().is_empty() {
            let blocks: Vec<Value> = assembler
                .blocks()
                .iter()
                .filter_map(|b| serde_json::to_value(b).ok())
                .collect();
            self.conversation
                .push(json!({"role": "assistant", "content": blocks}));
        }
        let _ = self.step(TurnEvent::RequestEnded);
        if let Some(failure) = failure {
            // C001-REQ-0224, C001-REQ-0225: an assistant message with the error category, then a
            // result of subtype success with is_error true and terminal reason api_error.
            let text = failure.to_string();
            let mut api = ApiAssistantMessage::new(
                "",
                model,
                vec![ContentBlock::Text { text: text.clone() }],
            );
            api.stop_reason = None;
            let mut message =
                AssistantMessage::new(MessageId::new_random(), self.spec.session_id, api);
            message.error = Some(failure.category.clone());
            self.emit(Message::Assistant(message)).await?;
            let status = match &failure.failure {
                oxigent_model::seam::ModelFailure::Status { status, .. } => Some(*status),
                _ => None,
            };
            return Ok(TurnOutcome {
                terminal_reason: Some(TerminalReason::ApiError),
                text,
                stop_reason: None,
                api_error_status: status,
            });
        }
        Ok(outcome_of_stop(
            assembler.stop_reason().cloned(),
            assembler.text(),
        ))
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

/// The outcome of a response by its stop reason (`state-machines.md` §1 end rows).
fn outcome_of_stop(stop_reason: Option<StopReason>, text: String) -> TurnOutcome {
    match stop_reason {
        Some(
            StopReason::EndTurn
            | StopReason::StopSequence
            | StopReason::MaxTokens
            | StopReason::Refusal,
        ) => TurnOutcome {
            terminal_reason: Some(TerminalReason::Completed),
            text,
            stop_reason,
            api_error_status: None,
        },
        Some(StopReason::Other(other)) => TurnOutcome {
            terminal_reason: None,
            text: format!("unknown stop reason {other}"),
            stop_reason: Some(StopReason::Other(other)),
            api_error_status: None,
        },
        Some(reason) => TurnOutcome {
            // tool_use, pause_turn and model_context_window_exceeded arrive with C001-T-023 and
            // the compaction tasks.
            terminal_reason: None,
            text: format!(
                "internal error: stop reason {} is not handled yet",
                serde_json::to_value(&reason)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_default()
            ),
            stop_reason: Some(reason),
            api_error_status: None,
        },
        None => TurnOutcome {
            terminal_reason: None,
            text: "the response ended without a stop reason".to_owned(),
            stop_reason: None,
            api_error_status: None,
        },
    }
}
