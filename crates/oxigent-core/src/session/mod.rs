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
pub mod cancel;
pub mod fallback;
pub mod init;
pub mod ledger;
pub mod limits;
pub mod pending;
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
use oxigent_model::seam::{BoxFuture, ModelClient, ModelFailure};
use oxigent_model::table::{Effort, ModelTable};
use oxigent_model::usage::UsageAccumulator;
use oxigent_protocol::{
    ApiAssistantMessage, ApiRetryMessage, ApiUserMessage, AssistantMessage, CompactBoundaryMessage,
    CompactMetadata, CompactTrigger, ContentBlock, DiagnosticCode, DiagnosticLevel, InfoLevel,
    InformationalMessage, Message, MessageId, PermissionDeniedMessage, PermissionMode, SessionId,
    Status, StatusMessage, StopReason, StreamEventMessage, SystemMessage, TerminalReason,
    ToolResultBlock, UserContentBlock, UserMessage,
};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::context::compact;
use crate::diagnostics::Diagnostics;
use crate::permission::gate::PermissionGate;
use crate::store::record::{self, Origin, ResponseFacts, TurnEndFacts};
use crate::store::transcript::Transcript;
use crate::tools::dispatch::{DispatchTool, Dispatcher};
use assemble::Assembler;
use fallback::Fallbacks;
use init::{InitFacts, init_message};
use limits::Limits;
use pending::{Input, Pending};
use result::{TurnOutcome, TurnStats, build_result};
use turn::Next;
use turn_state::{TurnEvent, TurnState};

/// Capacity of the output channel: the runtime waits when the application reads slowly.
pub const OUTPUT_CAPACITY: usize = 64;

/// Consecutive refilling compactions after which a turn ends (C001-REQ-1014).
pub const REFILL_LIMIT: u32 = 3;

/// The builder of a session's system prompt (C001-REQ-1006).
pub type PromptRebuild = Arc<dyn Fn() -> String + Send + Sync>;

/// What a session is started with.
#[derive(Clone)]
pub struct SessionSpec {
    /// The session ID.
    pub session_id: SessionId,
    /// The facts of the init message (model already resolved).
    pub init: InitFacts,
    /// The system prompt snapshot (C001-REQ-1105).
    pub system_prompt: String,
    /// The digest of the system prompt configuration, recorded with the prompt (C001-REQ-1105).
    pub system_prompt_digest: String,
    /// The project context of the session start, sent ahead of the first user prompt
    /// (C001-REQ-1107, C001-REQ-1108); `None` when no file contributes.
    pub project_context: Option<String>,
    /// The loader of subdirectory context, added when a file tool touches a subdirectory
    /// (C001-REQ-1110).
    pub context_loader: Option<Arc<crate::prompt::context::ContextLoader>>,
    /// The configured compaction threshold, already checked (C001-REQ-1016, C001-REQ-1017).
    pub compaction_threshold: Option<u64>,
    /// Where the session publishes the context space remaining for `allow_large` reads: the
    /// effective compaction threshold minus the context already used (C001-REQ-0453, C001-IF-012
    /// §3). The Read tool reads it (D-060). `None` publishes nothing.
    pub context_remaining: Option<Arc<std::sync::atomic::AtomicU64>>,
    /// Builds the system prompt again from the session's configuration after a compaction
    /// (C001-REQ-1006); `None` keeps the current prompt.
    pub prompt_rebuild: Option<PromptRebuild>,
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
    /// The max-turns limit and the budget (C001-REQ-0132 to C001-REQ-0134).
    pub limits: Limits,
    /// Runs at the start of every turn: the key helper of C001-T-050 and, after the first turn,
    /// the settings reload of C001-T-047.
    pub turn_start: Option<Arc<dyn TurnStart>>,
    /// The session's spill directory (C001-T-054); none in tests that do not spill.
    pub spill: Option<Arc<crate::store::spill::SpillDir>>,
    /// The ledger of secondary requests (WebFetch, WebSearch): drained into the run's usage
    /// and numbered by turn (C001-REQ-0627).
    pub secondary: Option<Arc<ledger::SecondaryLedger>>,
    /// The session transcript of a persisted session (C001-T-067); `None` when persistence is
    /// off.
    pub transcript: Option<Arc<Transcript>>,
    /// The session lock of a resumed or continued session, taken at start and held until the
    /// session ends, whether persistence is on or off (C001-IF-010 §5; C001-T-068).
    pub session_lock: Option<Arc<crate::store::lock::SessionLock>>,
    /// The state a resumed or continued session starts from (C001-T-069); `None` for a new one.
    pub resumed: Option<Resumed>,
}

/// The restored state of a resumed or continued session (C001-REQ-0912, C001-REQ-0915).
#[derive(Debug, Clone, Default)]
pub struct Resumed {
    /// The history the next request sends, the interrupted results of dangling calls included.
    pub history: Vec<Value>,
    /// The cumulative usage and cost per model the session recorded.
    pub model_usage: std::collections::BTreeMap<String, oxigent_protocol::ModelUsage>,
    /// Whether the transcript already holds the session's `system_prompt` record.
    pub system_prompt_saved: bool,
}

/// Work done at the start of every turn, before its first request: the key helper (C001-REQ-0207,
/// C001-REQ-0210) and, after the first turn, the settings reload (C001-REQ-0834 to
/// C001-REQ-0836). An `Err` fails that turn with terminal reason `turn_setup_failed` and its
/// text, sends no request, and leaves the session open (C001-REQ-0240).
pub trait TurnStart: Send + Sync {
    /// Runs before the turn's first request; `first` is true for the session's first turn.
    /// `cancel` is the turn's token: an interrupt of the turn or a cancel of the session cancels
    /// it, and the work it starts stops with it (C001-REQ-0243; C001-T-145).
    fn turn_start(
        &self,
        first: bool,
        cancel: &CancellationToken,
    ) -> BoxFuture<'static, Result<(), String>>;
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

/// Sends user messages to a session task. Clones address the same session; the session ends
/// when every handle is dropped and its queued inputs have run.
#[derive(Debug, Clone)]
pub struct SessionHandle {
    pending: Arc<Pending>,
    /// Dropped with the last handle, which tells an idle session task to end.
    _alive: mpsc::Sender<()>,
    /// The session's output, held weakly so a handle never keeps the stream open.
    output: mpsc::WeakSender<Message>,
    session_id: SessionId,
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
        self.pending
            .push(Input { id, content })
            .map_err(|_| SessionClosed)?;
        // A cooperative yield point: a sender in a loop cannot starve the session task.
        tokio::task::consume_budget().await;
        Ok(id)
    }

    /// Completes when the session task has ended.
    pub async fn closed(&self) {
        self.pending.wait_ended().await;
    }

    /// Closes the session: the running turn is interrupted (its result still comes), queued
    /// inputs are discarded, and the stream then ends (C001-REQ-0142). Later sends and interrupts
    /// fail with [`SessionClosed`].
    pub async fn close(&self) {
        self.pending.close();
    }

    /// Interrupts the running turn and completes when it has ended; a no-op while idle
    /// (C001-REQ-0137, C001-REQ-0139).
    ///
    /// # Errors
    ///
    /// [`SessionClosed`] after close or cancel, or once the session task has ended
    /// (C001-REQ-0143).
    pub async fn interrupt(&self) -> Result<(), SessionClosed> {
        self.pending.interrupt().await.map_err(|_| SessionClosed)
    }

    /// Cancels the session: the running request and tools stop, no result message comes and the
    /// stream ends (C001-REQ-0140).
    pub fn cancel(&self) {
        self.pending.cancel();
    }

    /// Emits the status message of a permission-mode change, carrying the new mode
    /// (C001-REQ-0712). The mode itself is held by the caller's
    /// [`ModeState`](crate::permission::mode::ModeState).
    ///
    /// # Errors
    ///
    /// [`SessionClosed`] once the stream is gone or the session was cancelled.
    pub async fn announce_mode(&self, mode: PermissionMode) -> Result<(), SessionClosed> {
        if self.pending.is_closing() {
            return Err(SessionClosed);
        }
        let output = self.output.upgrade().ok_or(SessionClosed)?;
        let mut status = StatusMessage::new(MessageId::new_random(), self.session_id, None);
        status.permission_mode = Some(mode);
        output
            .send(Message::System(SystemMessage::Status(status)))
            .await
            .map_err(|_| SessionClosed)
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
    let (alive, alive_rx) = mpsc::channel(1);
    let (output, messages) = mpsc::channel(OUTPUT_CAPACITY);
    let cancel = CancellationToken::new();
    let pending = Arc::new(Pending::new(cancel.clone()));
    let handle = SessionHandle {
        pending: Arc::clone(&pending),
        _alive: alive,
        output: output.downgrade(),
        session_id: spec.session_id,
    };
    tokio::spawn(run(
        spec,
        client,
        Some(Inbox { pending, alive_rx }),
        None,
        output,
        cancel,
    ));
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
    start_query_with(spec, client, prompt, id, CancellationToken::new())
}

/// As [`start_query_with_id`], cancelled through `cancel` (C001-REQ-0140): the running request
/// and tools stop, no result message comes and the stream ends.
#[must_use]
pub fn start_query_with(
    spec: SessionSpec,
    client: Arc<dyn ModelClient>,
    prompt: Vec<Value>,
    id: MessageId,
    cancel: CancellationToken,
) -> MessageStream {
    let (output, messages) = mpsc::channel(OUTPUT_CAPACITY);
    tokio::spawn(run(spec, client, None, Some((prompt, id)), output, cancel));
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
    /// The pending inputs of a `Client` session; `None` for a one-shot query.
    pending: Option<Arc<Pending>>,
    /// Turns started so far.
    turns_started: u32,
    /// Transcript records not yet written: written before the next model request and at the
    /// end of the turn (C001-REQ-0903).
    unsaved: Vec<Value>,
    /// Whether the transcript holds the session's `system_prompt` record (C001-REQ-1105).
    system_prompt_saved: bool,
    /// The context account of the agent-loop responses (C001-REQ-1001).
    account: crate::context::account::ContextAccount,
    /// The context size before a compaction that must run before the next request.
    compact_pending: Option<u64>,
    /// The files the file tools used, re-injected after a compaction (C001-REQ-1008).
    recent: crate::context::recent_files::RecentFiles,
    /// Consecutive compactions of the turn whose first response reached the threshold again
    /// (C001-REQ-1014).
    refills: u32,
    /// Whether the next recorded response is the first one after a compaction.
    first_after_compaction: bool,
}

/// What a `Client` session task reads its inputs from.
struct Inbox {
    pending: Arc<Pending>,
    alive_rx: mpsc::Receiver<()>,
}

/// Marks the queue as ended when the session task returns, however it returns.
struct EndGuard(Option<Arc<Pending>>);

impl Drop for EndGuard {
    fn drop(&mut self) {
        if let Some(pending) = &self.0 {
            pending.end();
        }
    }
}

/// The output channel is gone: the stream was dropped, which cancels the session.
struct StreamDropped;

/// Removes the session's per-query spill directory when dropped (C001-REQ-0927).
struct SpillEnd(Option<Arc<crate::store::spill::SpillDir>>);

impl Drop for SpillEnd {
    fn drop(&mut self) {
        if let Some(spill) = &self.0 {
            spill.remove();
        }
    }
}

async fn run(
    spec: SessionSpec,
    client: Arc<dyn ModelClient>,
    inbox: Option<Inbox>,
    prompt: Option<(Vec<Value>, MessageId)>,
    output: mpsc::Sender<Message>,
    cancel: CancellationToken,
) {
    let _end = EndGuard(inbox.as_ref().map(|i| Arc::clone(&i.pending)));
    // Dropping the stream cancels the session (C001-REQ-0141).
    let _watcher = cancel::watch_stream(&output, &cancel);
    let resumed = spec.resumed.clone().unwrap_or_default();
    let (spec_table, spec_model, spec_threshold) = (
        spec.table,
        spec.init.model.clone(),
        spec.compaction_threshold,
    );
    let mut session = Session {
        pending: inbox.as_ref().map(|i| Arc::clone(&i.pending)),
        model: spec.init.model.clone(),
        fallbacks: Fallbacks::new(spec.fallback_models.clone()),
        client,
        output,
        conversation: resumed.history,
        usage: UsageAccumulator::from_models(resumed.model_usage),
        state: TurnState::Idle,
        cancel,
        spec,
        turns_started: 0,
        unsaved: Vec::new(),
        system_prompt_saved: resumed.system_prompt_saved,
        account: crate::context::account::ContextAccount::new(
            spec_table,
            &spec_model,
            spec_threshold,
        ),
        compact_pending: None,
        recent: crate::context::recent_files::RecentFiles::default(),
        refills: 0,
        first_after_compaction: false,
    };
    // D-060: before the first response the remaining space is the effective threshold.
    session.publish_remaining();
    // C001-REQ-0927: a per-query spill directory is removed when the session ends, before the
    // output stream closes (locals drop in reverse order), also on cancel and drop.
    let _spill = SpillEnd(session.spec.spill.clone());
    let init = init_message(session.spec.session_id, &session.spec.init);
    if session.emit(init).await.is_err() {
        return;
    }
    // C001-REQ-0833: the withheld sensitive keys, by name only.
    if !session.spec.init.withheld_keys.is_empty() {
        let keys = &session.spec.init.withheld_keys;
        let mut notice = InformationalMessage::new(
            MessageId::new_random(),
            session.spec.session_id,
            InfoLevel::Info,
            format!(
                "settings not in effect until the folder is trusted: {}",
                keys.join(", ")
            ),
        );
        notice.tag = Some("settings_not_in_effect".to_owned());
        notice.keys.clone_from(keys);
        if session
            .emit(Message::System(SystemMessage::Informational(notice)))
            .await
            .is_err()
        {
            return;
        }
    }
    if let Some((prompt, id)) = prompt {
        let _ = session
            .turn(vec![Input {
                id,
                content: prompt,
            }])
            .await;
        return;
    }
    let Some(Inbox {
        pending,
        mut alive_rx,
    }) = inbox
    else {
        return;
    };
    let mut handles_alive = true;
    loop {
        // Idle: wait for inputs, the last handle to go, or the stream to be dropped.
        let inputs = tokio::select! {
            inputs = pending.wait_inputs() => inputs,
            None = alive_rx.recv(), if handles_alive => {
                // Every handle is gone: the session stops (C001-REQ-0141).
                handles_alive = false;
                pending.cancel();
                continue;
            }
            () = session.output.closed() => None,
            () = session.cancel.cancelled() => None,
        };
        let Some(inputs) = inputs else { return };
        if session.turn(inputs).await.is_err() {
            return;
        }
    }
}

impl Session {
    /// Publishes the context space remaining for `allow_large` reads (D-060; C001-REQ-0453): the
    /// effective threshold minus the context already used.
    fn publish_remaining(&self) {
        if let Some(gauge) = &self.spec.context_remaining {
            gauge.store(
                self.account.remaining(),
                std::sync::atomic::Ordering::SeqCst,
            );
        }
    }

    async fn emit(&self, message: Message) -> Result<(), StreamDropped> {
        self.output.send(message).await.map_err(|_| StreamDropped)
    }

    /// Moves the turn on; a forbidden transition becomes an internal error result.
    fn step(&mut self, event: TurnEvent) -> Result<(), String> {
        self.state = self.state.next(event).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// One turn for these inputs (one user message holding their content, in order).
    async fn turn(&mut self, inputs: Vec<Input>) -> Result<(), StreamDropped> {
        let started = Instant::now();
        self.usage.start_turn();
        if let Some(ledger) = &self.spec.secondary {
            ledger.start_turn();
        }
        let mut stats = TurnStats {
            user_message_uuids: inputs.iter().map(|i| i.id).collect(),
            ..TurnStats::default()
        };
        let content: Vec<Value> = inputs.into_iter().flat_map(|i| i.content).collect();
        self.turns_started += 1;
        // C001-REQ-1014: the refill count starts again in each turn.
        self.refills = 0;
        // The turn's token exists and is registered from the start of its setup, so that an
        // interrupt during the setup reaches the key helper's run (C001-REQ-0243; C001-T-145).
        let turn_cancel = self.cancel.child_token();
        if let Some(pending) = &self.pending {
            pending.begin_turn(turn_cancel.clone());
        }
        let setup = match &self.spec.turn_start {
            Some(hook) => hook.turn_start(self.turns_started == 1, &turn_cancel).await,
            _ => Ok(()),
        };
        // The transcript is created at the first turn's setup (C001-REQ-0901; D-017).
        let setup = match (setup, &self.spec.transcript) {
            (Ok(()), Some(transcript)) => transcript.open().await.map_err(|e| e.to_string()),
            (setup, _) => setup,
        };
        let outcome = match self
            .step(TurnEvent::Start)
            .and(setup)
            .and_then(|()| self.step(TurnEvent::SetupDone))
        {
            Err(internal) => TurnOutcome {
                terminal_reason: Some(TerminalReason::TurnSetupFailed),
                text: internal,
                stop_reason: None,
                api_error_status: None,
            },
            Ok(()) if self.spec.limits.budget_spent(self.usage.total_cost_usd()) => {
                // A spent budget refuses the turn without a request (C001-REQ-0134).
                let _ = self.step(TurnEvent::RequestEnded);
                let reached = self.spec.limits.budget_text(self.usage.total_cost_usd());
                TurnOutcome {
                    terminal_reason: Some(reached.reason),
                    text: reached.text,
                    stop_reason: None,
                    api_error_status: None,
                }
            }
            Ok(()) => {
                // The prompt joins the history only once its record is written; a failed append
                // ends the turn with `turn_setup_failed` and no request (C001-IF-010 §1).
                let first = stats.user_message_uuids.first().copied();
                match self.save_prompt(first, &content).await {
                    Err(text) => write_failure(text, 0),
                    Ok(()) => {
                        self.conversation
                            .push(json!({"role": "user", "content": content}));
                        self.request(&mut stats, &turn_cancel).await?
                    }
                }
            }
        };
        if self.cancel.is_cancelled() {
            // A cancelled session yields no result message (C001-REQ-0140); the completed
            // messages are still written.
            let _ = self.flush_records().await;
            self.end_turn();
            return Err(StreamDropped);
        }
        // The completed messages are written before the turn ends (C001-REQ-0903); a failure
        // ends the turn as an error (C001-REQ-0145).
        let mut outcome = outcome;
        if let Err(text) = self.flush_records().await {
            outcome = write_failure(text, stats.num_turns);
        }
        stats.duration = started.elapsed();
        self.drain_secondary();
        stats.usage = self.usage.turn_usage();
        stats.model_usage = self.usage.model_usage().clone();
        stats.total_cost_usd = self.usage.total_cost_usd();
        if self.state != TurnState::Ending {
            // Reach Ending from wherever the turn stopped (setup failure included).
            self.state = TurnState::Ending;
        }
        let mut result = build_result(self.spec.session_id, &outcome, &stats);
        // The session metadata of the turn (C001-REQ-0904).
        if let Err(text) = self.save_turn_end(&result, &stats).await {
            result = build_result(
                self.spec.session_id,
                &write_failure(text, stats.num_turns),
                &stats,
            );
        }
        let emitted = self.emit(Message::Result(result)).await;
        self.end_turn();
        emitted?;
        let _ = self.step(TurnEvent::ResultEmitted);
        self.state = TurnState::Idle;
        Ok(())
    }

    /// Tells `interrupt` that the running turn has ended.
    fn end_turn(&self) {
        if let Some(pending) = &self.pending {
            pending.end_turn();
        }
    }

    /// The turn's request-response cycle (C001-T-023): requests until a stop reason ends the
    /// turn, running each response's tool calls in between.
    async fn request(
        &mut self,
        stats: &mut TurnStats,
        turn_cancel: &CancellationToken,
    ) -> Result<TurnOutcome, StreamDropped> {
        let turn_cancel = turn_cancel.clone();
        let mut dispatcher = Dispatcher::new(
            self.spec.tools.clone(),
            Arc::clone(&self.spec.gate),
            self.spec.session_id,
            self.spec.init.cwd.clone(),
        );
        if let Some(spill) = &self.spec.spill {
            dispatcher = dispatcher.with_spill(Arc::clone(spill));
        }
        // Whether a compaction already ran for the request about to be sent (C001-REQ-1011).
        let mut compacted_for_request = false;
        loop {
            // Every completed message is on disk before the next request (C001-REQ-0903).
            if let Err(text) = self.flush_records().await {
                return Ok(write_failure(text, stats.num_turns));
            }
            // C001-REQ-1001: the latest response reached the threshold; compact first.
            if let Some(pre_tokens) = self.compact_pending.take() {
                // C001-REQ-1014: no fourth compaction after 3 that refilled the window.
                if self.refills >= REFILL_LIMIT {
                    let _ = self.step(TurnEvent::ThresholdReached);
                    let _ = self.step(TurnEvent::CompactionEnded);
                    self.state = TurnState::Ending;
                    return Ok(TurnOutcome {
                        terminal_reason: Some(TerminalReason::RapidRefillBreaker),
                        text: format!(
                            "compaction stopped because the window refilled: the first response \
                             after each of {REFILL_LIMIT} consecutive compactions reached the \
                             threshold again"
                        ),
                        stop_reason: None,
                        api_error_status: None,
                    });
                }
                if let Some(outcome) = self.compact(pre_tokens, &turn_cancel).await? {
                    return Ok(outcome);
                }
            }
            let (assembler, failure) = self.one_request(stats, &turn_cancel).await?;
            if turn_cancel.is_cancelled() {
                // Interrupted while the response streamed (C001-REQ-0137): its complete blocks
                // stay in the history, its calls get the interrupted result (C001-REQ-0138).
                self.append_response(&assembler);
                let calls = turn::tool_calls(assembler.raw_blocks());
                self.answer(&turn::unanswered(&calls), true, Origin::Interrupted)
                    .await?;
                let _ = self.step(TurnEvent::Interrupt);
                return Ok(TurnOutcome {
                    terminal_reason: Some(TerminalReason::AbortedStreaming),
                    text: "the turn was interrupted while a response streamed".to_owned(),
                    stop_reason: assembler.stop_reason().cloned(),
                    api_error_status: None,
                });
            }
            if let Some(failure) = failure {
                // HTTP 529 after the last retry moves to the next fallback (C001-REQ-0215).
                if failure.is_overload_exhausted() && self.switch_model("persistent overload") {
                    let _ = self.step(TurnEvent::Resend);
                    continue;
                }
                if let ModelFailure::Status {
                    status, message, ..
                } = &failure.failure
                    && compact::is_prompt_too_long(*status, message)
                {
                    // C001-REQ-1011: compact once and send the request again; C001-REQ-1013:
                    // otherwise the turn ends as prompt_too_long.
                    if !compacted_for_request && compact::tail_start(&self.conversation).is_some() {
                        compacted_for_request = true;
                        let _ = self.step(TurnEvent::WindowExceeded);
                        let pre_tokens = self.account.size();
                        if let Some(outcome) = self.compact(pre_tokens, &turn_cancel).await? {
                            return Ok(outcome);
                        }
                        continue;
                    }
                    let _ = self.step(TurnEvent::RequestEnded);
                    return Ok(TurnOutcome {
                        terminal_reason: Some(TerminalReason::PromptTooLong),
                        text: format!(
                            "the prompt is too long for the model's context window: {message}"
                        ),
                        stop_reason: None,
                        api_error_status: None,
                    });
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
            // C001-REQ-1012: a full window compacts, then the request is sent again without the
            // cut response.
            if stop_reason == Some(StopReason::ModelContextWindowExceeded)
                && !compacted_for_request
                && compact::tail_start(&self.conversation).is_some()
            {
                compacted_for_request = true;
                let _ = self.step(TurnEvent::WindowExceeded);
                let pre_tokens = self.account.size();
                if let Some(outcome) = self.compact(pre_tokens, &turn_cancel).await? {
                    return Ok(outcome);
                }
                continue;
            }
            compacted_for_request = false;
            self.append_response(&assembler);
            let calls = turn::tool_calls(assembler.raw_blocks());
            let next = turn::next_step(stop_reason.as_ref());
            if matches!(next, Next::RunTools | Next::Continue)
                && let Some(reached) = self
                    .spec
                    .limits
                    .reached(stats.num_turns, self.usage.total_cost_usd())
            {
                // The turn would continue: it ends at the limit, its calls not run
                // (C001-REQ-0132, C001-REQ-0133); their results name the limit.
                let why = if reached.reason == TerminalReason::MaxTurns {
                    "The tool call was not run: the turn reached the max-turns limit."
                } else {
                    "The tool call was not run: the session's budget is exhausted."
                };
                self.answer(
                    &turn::unanswered_with(&calls, why),
                    true,
                    Origin::ToolResults,
                )
                .await?;
                let _ = self.step(TurnEvent::RequestEnded);
                return Ok(TurnOutcome {
                    terminal_reason: Some(reached.reason),
                    text: reached.text,
                    stop_reason,
                    api_error_status: None,
                });
            }
            match next {
                Next::RunTools => {
                    // The response is on disk before its calls run, so a process killed during a
                    // tool leaves the call recorded without a result (C001-REQ-0917).
                    if let Err(text) = self.flush_records().await {
                        return Ok(write_failure(text, stats.num_turns));
                    }
                    let _ = self.step(TurnEvent::ToolUse);
                    // C001-REQ-1110: the files the file tools touch, for subdirectory context.
                    let touched: Vec<(String, std::path::PathBuf)> = calls
                        .iter()
                        .filter(|c| matches!(c.name.as_str(), "Read" | "Write" | "Edit"))
                        .filter_map(|c| {
                            c.input["file_path"]
                                .as_str()
                                .map(|p| (c.id.clone(), std::path::PathBuf::from(p)))
                        })
                        .collect();
                    let dispatched = dispatcher.dispatch(calls, &turn_cancel).await;
                    self.drain_secondary();
                    // C001-REQ-0765, C001-REQ-0766: announce each denial and list it in the result.
                    for denial in &dispatched.denials {
                        let message = PermissionDeniedMessage::new(
                            MessageId::new_random(),
                            self.spec.session_id,
                            &denial.tool_name,
                            &denial.tool_use_id,
                            denial.tool_input.clone(),
                            &denial.reason,
                        );
                        self.emit(Message::System(SystemMessage::PermissionDenied(message)))
                            .await?;
                    }
                    // C001-REQ-0712: a set-mode update of a callback answer is announced.
                    if let Some(mode) = self.spec.gate.take_mode_change() {
                        let mut status =
                            StatusMessage::new(MessageId::new_random(), self.spec.session_id, None);
                        status.permission_mode = Some(mode);
                        self.emit(Message::System(SystemMessage::Status(status)))
                            .await?;
                    }
                    stats
                        .permission_denials
                        .extend(dispatched.denials.iter().cloned());
                    let context = self.subdirectory_context(&touched, &dispatched.results);
                    self.answer_with(&dispatched.results, context, false, Origin::ToolResults)
                        .await?;
                    if dispatched.interrupted || turn_cancel.is_cancelled() {
                        // Queued inputs stay queued and start the next turn.
                        let _ = self.step(TurnEvent::Interrupt);
                        let text = if dispatched.interrupted {
                            "the turn was interrupted by a permission decision"
                        } else {
                            "the turn was interrupted while tools ran"
                        };
                        return Ok(TurnOutcome {
                            terminal_reason: Some(TerminalReason::AbortedTools),
                            text: text.to_owned(),
                            stop_reason,
                            api_error_status: None,
                        });
                    }
                    self.deliver_pending(stats);
                    let _ = self.step(TurnEvent::ToolsDone);
                }
                Next::Continue => {
                    self.deliver_pending(stats);
                    let _ = self.step(TurnEvent::Resend);
                }
                Next::Complete => {
                    let unanswered = if stop_reason == Some(StopReason::MaxTokens) {
                        turn::unanswered_with(
                            &calls,
                            "The tool call was not run: the response was truncated at max_tokens (truncated response).",
                        )
                    } else {
                        turn::unanswered(&calls)
                    };
                    self.answer(&unanswered, true, Origin::ToolResults).await?;
                    let _ = self.step(TurnEvent::RequestEnded);
                    return Ok(TurnOutcome {
                        terminal_reason: Some(TerminalReason::Completed),
                        text: assembler.text(),
                        stop_reason,
                        api_error_status: None,
                    });
                }
                Next::Fail(text) => {
                    self.answer(&turn::unanswered(&calls), true, Origin::ToolResults)
                        .await?;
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
                project_context: spec.project_context.as_deref(),
                tools: &spec.tool_definitions,
                messages: &self.conversation,
                thinking: spec.thinking,
                effort: spec.effort,
            },
        );
        for left_out in &assembled.left_out {
            spec.diagnostics.emit(
                DiagnosticLevel::Warning,
                Some(DiagnosticCode::ModelUnsupportedParameter),
                left_out.to_string(),
            );
        }
        if let (Some(ledger), Some(model)) = (&spec.secondary, assembled.request.model()) {
            // WebSearch sends its secondary request to the query's current model (C001-REQ-0626).
            ledger.set_model(model);
        }
        let api_started = Instant::now();
        stats.num_turns += 1;
        // A debug trace per model request (C001-REQ-0151); it names no secret.
        spec.diagnostics.emit(
            DiagnosticLevel::Debug,
            None,
            format!(
                "model request {} of the turn to {}",
                stats.num_turns, self.model
            ),
        );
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
        if failure.is_none() {
            // C001-REQ-1001: the context size of the latest agent-loop response decides whether
            // the next request is preceded by a compaction.
            self.account.record_response(&assembler.usage().usage);
            self.publish_remaining();
            if self.account.threshold_reached() {
                // C001-REQ-1014: the first response after a compaction that reaches the
                // threshold again counts as a refill; any other resets the count.
                if self.first_after_compaction {
                    self.refills += 1;
                } else {
                    self.refills = 0;
                }
                self.compact_pending = Some(self.account.size());
            }
            self.first_after_compaction = false;
        }
        Ok((assembler, failure))
    }

    /// Adds the inputs queued during the turn to the next request (C001-REQ-0112): after the
    /// tool results of the last user message, or as a new user message after an assistant one.
    fn deliver_pending(&mut self, stats: &mut TurnStats) {
        let Some(pending) = &self.pending else { return };
        let inputs = pending.take_all();
        if inputs.is_empty() {
            return;
        }
        stats.user_message_uuids.extend(inputs.iter().map(|i| i.id));
        let first = inputs[0].id;
        let mut content: Vec<Value> = inputs.into_iter().flat_map(|i| i.content).collect();
        self.save(first, Origin::Prompt, &content, None);
        if let Some(last) = self.conversation.last_mut()
            && last["role"] == "user"
            && let Some(blocks) = last["content"].as_array_mut()
        {
            blocks.append(&mut content);
            return;
        }
        self.conversation
            .push(json!({"role": "user", "content": content}));
    }

    /// Appends a response's content to the conversation, unchanged: thinking signatures included
    /// (C001-REQ-0220, C001-REQ-0108).
    fn append_response(&mut self, assembler: &Assembler) {
        if !assembler.raw_blocks().is_empty() {
            let usage = assembler.usage();
            let facts = ResponseFacts {
                api_message_id: usage.id.clone().unwrap_or_default(),
                model: usage.model.clone().unwrap_or_else(|| self.model.clone()),
                stop_reason: assembler.stop_reason().cloned(),
                usage: usage.usage,
            };
            self.save(
                MessageId::new_random(),
                Origin::Response,
                assembler.raw_blocks(),
                Some(&facts),
            );
            self.conversation
                .push(json!({"role": "assistant", "content": assembler.raw_blocks()}));
        }
    }

    /// Queues the transcript record of a completed message (C001-REQ-0903).
    fn save(
        &mut self,
        uuid: MessageId,
        origin: Origin,
        content: &[Value],
        response: Option<&ResponseFacts>,
    ) {
        if self.spec.transcript.is_some() && !content.is_empty() {
            self.unsaved.push(record::message(
                self.spec.session_id,
                uuid,
                origin,
                content,
                response,
            ));
        }
    }

    /// Writes the session's `system_prompt` record when the transcript lacks it, then the turn's
    /// prompt record (C001-IF-010 §1; architecture §6.2 "Prompt record before the history").
    async fn save_prompt(
        &mut self,
        first: Option<MessageId>,
        content: &[Value],
    ) -> Result<(), String> {
        let Some(transcript) = self.spec.transcript.clone() else {
            return Ok(());
        };
        if !self.system_prompt_saved {
            transcript
                .append(vec![record::system_prompt(
                    self.spec.session_id,
                    &self.spec.system_prompt,
                    &self.spec.system_prompt_digest,
                )])
                .await
                .map_err(|e| e.to_string())?;
            self.system_prompt_saved = true;
        }
        if let Some(first) = first {
            self.save(first, Origin::Prompt, content, None);
        }
        self.flush_records().await
    }

    /// Writes the queued records; the error text names the transcript.
    async fn flush_records(&mut self) -> Result<(), String> {
        let records = std::mem::take(&mut self.unsaved);
        match &self.spec.transcript {
            // Not created: the turn's setup already failed on it.
            Some(transcript) if transcript.path().is_some() => {
                transcript.append(records).await.map_err(|e| e.to_string())
            }
            _ => Ok(()),
        }
    }

    /// Writes the `turn_end` record of `result` (C001-REQ-0904).
    async fn save_turn_end(
        &mut self,
        result: &oxigent_protocol::ResultMessage,
        stats: &TurnStats,
    ) -> Result<(), String> {
        let Some(transcript) = self.spec.transcript.clone() else {
            return Ok(());
        };
        let Some(cwd) = transcript.canonical_cwd() else {
            return Ok(());
        };
        let facts = TurnEndFacts {
            result_uuid: result.uuid,
            subtype: result.subtype.clone(),
            terminal_reason: result.terminal_reason.clone(),
            cwd: cwd.to_owned(),
            model: self.model.clone(),
            permission_mode: transcript.mode_or(&self.spec.init.permission_mode),
            model_usage: stats.model_usage.clone(),
            total_cost_usd: stats.total_cost_usd,
        };
        transcript
            .append(vec![record::turn_end(self.spec.session_id, &facts)])
            .await
            .map_err(|e| e.to_string())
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
        self.account.set_model(&next);
        self.publish_remaining();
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
        origin: Origin,
    ) -> Result<(), StreamDropped> {
        self.answer_with(results, None, synthetic, origin).await
    }

    /// The subdirectory context that the successful file-tool calls `touched` add
    /// (C001-REQ-1110): one context block for the directories not loaded yet, or `None`. The
    /// files of those calls become the most recently used ones (C001-REQ-1008); a denied or failed
    /// call uses no file.
    fn subdirectory_context(
        &mut self,
        touched: &[(String, std::path::PathBuf)],
        results: &[ToolResultBlock],
    ) -> Option<String> {
        let used: Vec<&std::path::PathBuf> = touched
            .iter()
            .filter(|(id, _)| results.iter().any(|r| r.tool_use_id == *id && !r.is_error))
            .map(|(_, path)| path)
            .collect();
        for path in &used {
            let absolute = if path.is_absolute() {
                (*path).clone()
            } else {
                self.spec.init.cwd.join(path)
            };
            self.recent.touch(absolute);
        }
        let loader = self.spec.context_loader.as_ref()?;
        let texts: Vec<String> = used
            .iter()
            .filter_map(|path| loader.on_touch(path))
            .collect();
        (!texts.is_empty())
            .then(|| format!("<project-context>{}</project-context>", texts.join("\n\n")))
    }

    /// As [`Self::answer`], with a context block after the results (C001-REQ-1110).
    async fn answer_with(
        &mut self,
        results: &[ToolResultBlock],
        context: Option<String>,
        synthetic: bool,
        origin: Origin,
    ) -> Result<(), StreamDropped> {
        if results.is_empty() {
            return Ok(());
        }
        let mut content: Vec<Value> = results.iter().map(turn::tool_result_json).collect();
        if let Some(text) = &context {
            content.push(json!({"type": "text", "text": text}));
        }
        let id = MessageId::new_random();
        self.save(id, origin, &content, None);
        self.conversation
            .push(json!({"role": "user", "content": content}));
        let blocks = results
            .iter()
            .cloned()
            .map(UserContentBlock::ToolResult)
            .chain(context.map(|text| UserContentBlock::Text { text }))
            .collect();
        let mut message = UserMessage::new(id, self.spec.session_id, ApiUserMessage::new(blocks));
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

    /// A status message with `status`, `None` clearing it (C001-REQ-1004).
    async fn emit_status(&self, status: Option<Status>) -> Result<(), StreamDropped> {
        let message = StatusMessage::new(MessageId::new_random(), self.spec.session_id, status);
        self.emit(Message::System(SystemMessage::Status(message)))
            .await
    }

    /// Compacts the conversation (`40-domain/state-machines.md` §6): status `compacting`, the
    /// summary request to the current model with the compaction prompt (C001-REQ-1003), the
    /// history replaced by the summary and the tail, the compact boundary (C001-REQ-1005) and its
    /// record (C001-REQ-1010), the status cleared. `Some` ends the turn: the summary request
    /// failed (C001-REQ-1015, no boundary), it was cancelled, or the record could not be written.
    /// Without history before the tail nothing is compacted.
    async fn compact(
        &mut self,
        pre_tokens: u64,
        turn_cancel: &CancellationToken,
    ) -> Result<Option<TurnOutcome>, StreamDropped> {
        self.compact_pending = None;
        let Some(start) = compact::tail_start(&self.conversation) else {
            return Ok(None);
        };
        self.state = TurnState::Compacting;
        self.emit_status(Some(Status::Compacting)).await?;
        let messages = compact::summary_request_messages(&self.conversation[..start]);
        let spec = &self.spec;
        // The session's prefix (system prompt, project context, tools), so a warm cache serves it.
        let assembled = assemble_request(
            spec.table,
            &RequestParts {
                model: &self.model,
                system: &spec.system_prompt,
                project_context: spec.project_context.as_deref(),
                tools: &spec.tool_definitions,
                messages: &messages,
                thinking: spec.thinking,
                effort: spec.effort,
            },
        );
        spec.diagnostics.emit(
            DiagnosticLevel::Debug,
            None,
            format!("summary request to {} (compaction)", self.model),
        );
        let mut stream = send_with_retry(
            Arc::clone(&self.client),
            assembled.request,
            spec.retry,
            turn_cancel.child_token(),
            default_jitter(),
        );
        let mut assembler = Assembler::new(spec.session_id);
        let mut failure = None;
        while let Some(item) = stream.next().await {
            match item {
                Ok(RetryItem::Event(event)) => {
                    let _ = assembler.push(&event);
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
        // The summary request's usage counts toward the turn's usage and cost.
        self.record_usage(&assembler);
        if turn_cancel.is_cancelled() {
            self.emit_status(None).await?;
            self.state = TurnState::Requesting;
            let _ = self.step(TurnEvent::Interrupt);
            return Ok(Some(TurnOutcome {
                terminal_reason: Some(TerminalReason::AbortedStreaming),
                text: "the turn was interrupted while the conversation was compacted".to_owned(),
                stop_reason: None,
                api_error_status: None,
            }));
        }
        let summary = match failure {
            None => compact::summary_text(assembler.raw_blocks()),
            Some(failure) => {
                self.emit_status(None).await?;
                // C001-REQ-1013: a summary request rejected as too long cannot be compacted.
                if let ModelFailure::Status {
                    status, message, ..
                } = &failure.failure
                    && compact::is_prompt_too_long(*status, message)
                {
                    let _ = self.step(TurnEvent::CompactionEnded);
                    self.state = TurnState::Ending;
                    return Ok(Some(TurnOutcome {
                        terminal_reason: Some(TerminalReason::PromptTooLong),
                        text: format!(
                            "the prompt is too long for the model's context window, also for \
                             the summary request of the compaction: {message}"
                        ),
                        stop_reason: None,
                        api_error_status: None,
                    }));
                }
                // C001-REQ-1015: the status is cleared, no boundary, the turn ends as api_error.
                self.state = TurnState::Requesting;
                return self.api_failure(failure).await.map(Some);
            }
        };
        let Some(summary) = summary else {
            self.emit_status(None).await?;
            self.state = TurnState::Ending;
            return Ok(Some(TurnOutcome {
                terminal_reason: Some(TerminalReason::ApiError),
                text: "the summary request of the compaction returned no text".to_owned(),
                stop_reason: None,
                api_error_status: None,
            }));
        };
        let tail = self.conversation[start..].to_vec();
        self.conversation = compact::compacted(&summary, &tail);
        // C001-T-075: the rebuild (C001-REQ-1006 to C001-REQ-1009). The recently used files join
        // the summary message, the project context is read again from disk, the subdirectory
        // context loads again on the next file use and the system prompt is built again.
        let files = crate::context::rebuild::recent_file_blocks(&self.recent);
        if let Some(blocks) = self
            .conversation
            .first_mut()
            .and_then(|m| m["content"].as_array_mut())
        {
            blocks.extend(files);
        }
        if let Some(loader) = &self.spec.context_loader {
            loader.forget_subdirectories();
            self.spec.project_context = loader.at_start();
        }
        let rebuilt = self.spec.prompt_rebuild.as_ref().map(|rebuild| rebuild());
        let boundary = MessageId::new_random();
        if self.spec.transcript.is_some() {
            self.unsaved.push(record::compaction(
                self.spec.session_id,
                boundary,
                "auto",
                pre_tokens,
                &summary,
            ));
        }
        if let Some(prompt) = rebuilt {
            if self.spec.transcript.is_some() {
                self.unsaved.push(record::system_prompt(
                    self.spec.session_id,
                    &prompt,
                    &self.spec.system_prompt_digest,
                ));
            }
            self.spec.system_prompt = prompt;
        }
        let message = CompactBoundaryMessage::new(
            boundary,
            self.spec.session_id,
            CompactMetadata::new(CompactTrigger::Auto, pre_tokens),
        );
        // The status is cleared first, then the boundary follows (C001-TS-1219: status
        // "compacting", a status message without a status, then the compact-boundary message).
        self.emit_status(None).await?;
        self.emit(Message::System(SystemMessage::CompactBoundary(message)))
            .await?;
        let written = self.flush_records().await;
        if let Err(text) = written {
            self.state = TurnState::Ending;
            return Ok(Some(TurnOutcome {
                terminal_reason: None,
                text,
                stop_reason: None,
                api_error_status: None,
            }));
        }
        let _ = self.step(TurnEvent::SummaryApplied);
        self.state = TurnState::Requesting;
        self.first_after_compaction = true;
        Ok(None)
    }

    fn record_usage(&mut self, assembler: &Assembler) {
        // C001-REQ-0232 (D-061): each request is priced by the model the session sent it to. The
        // answer can name a dated snapshot ID (claude-haiku-4-5-20251001) that the model table
        // does not list, which would count as 0 USD.
        let mut usage = assembler.usage().clone();
        if usage.model.is_some() {
            usage.model = Some(self.model.clone());
        }
        self.record_response(&usage);
    }

    /// Adds the usage of the secondary requests made since the last drain (C001-REQ-0627).
    fn drain_secondary(&mut self) {
        let Some(ledger) = self.spec.secondary.clone() else {
            return;
        };
        for usage in ledger.drain() {
            self.record_response(&usage);
        }
    }

    fn record_response(&mut self, usage: &oxigent_model::usage::ResponseUsage) {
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

/// The outcome of a turn ended by a failed transcript write (C001-REQ-0145): terminal reason
/// `turn_setup_failed` before the turn's first model request, none after it.
fn write_failure(text: String, requests: u32) -> TurnOutcome {
    TurnOutcome {
        terminal_reason: (requests == 0).then_some(TerminalReason::TurnSetupFailed),
        text,
        stop_reason: None,
        api_error_status: None,
    }
}
