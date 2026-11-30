//! Mocked model client (C001-T-009, C001-REQ-0102, C001-NFR-001).
//!
//! Serves scripted turns in order: each turn is a stream of raw events (with optional delays on
//! the tokio clock, so a paused clock makes them instant) or a failure. Every request is recorded
//! for the test to read. Nothing is spawned and nothing touches the network.
//!
//! Available with the non-default feature `mock`, used only as a dev-dependency.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use futures_util::stream;
use serde_json::json;
use tokio_util::sync::CancellationToken;

use crate::seam::{BoxFuture, EventStream, ModelClient, ModelFailure, ModelRequest, RawEvent};

/// One scripted step of a response stream.
#[derive(Debug, Clone)]
struct Step {
    delay: Duration,
    item: Result<RawEvent, ModelFailure>,
}

#[derive(Debug, Clone)]
enum Outcome {
    Stream(Vec<Step>),
    Failure(ModelFailure),
}

/// One scripted response of the mocked model client.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use oxigent_model::mock::Turn;
/// use oxigent_model::seam::RawEvent;
///
/// let turn = Turn::stream()
///     .header_delay(Duration::from_millis(50))
///     .event(RawEvent::new("ping", serde_json::json!({"type": "ping"})));
/// # let _ = turn;
/// ```
#[derive(Debug, Clone)]
pub struct Turn {
    header_delay: Duration,
    outcome: Outcome,
}

impl Turn {
    /// A response whose stream is empty so far; add events with [`Turn::event`].
    #[must_use]
    pub fn stream() -> Self {
        Self {
            header_delay: Duration::ZERO,
            outcome: Outcome::Stream(Vec::new()),
        }
    }

    /// An attempt that fails before any event, after the header delay.
    #[must_use]
    pub fn failure(failure: ModelFailure) -> Self {
        Self {
            header_delay: Duration::ZERO,
            outcome: Outcome::Failure(failure),
        }
    }

    /// A complete text response: `message_start`, one text block with one delta,
    /// `message_delta` with stop reason `end_turn`, `message_stop`.
    #[must_use]
    pub fn text(model: &str, text: &str) -> Self {
        let usage = json!({"input_tokens": 10, "output_tokens": 0,
                           "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0});
        Self::stream()
            .event(RawEvent::new(
                "message_start",
                json!({"type": "message_start", "message": {
                    "id": "msg_mock", "type": "message", "role": "assistant", "model": model,
                    "content": [], "stop_reason": null, "usage": usage}}),
            ))
            .event(RawEvent::new(
                "content_block_start",
                json!({"type": "content_block_start", "index": 0,
                       "content_block": {"type": "text", "text": ""}}),
            ))
            .event(RawEvent::new(
                "content_block_delta",
                json!({"type": "content_block_delta", "index": 0,
                       "delta": {"type": "text_delta", "text": text}}),
            ))
            .event(RawEvent::new(
                "content_block_stop",
                json!({"type": "content_block_stop", "index": 0}),
            ))
            .event(RawEvent::new(
                "message_delta",
                json!({"type": "message_delta", "delta": {"stop_reason": "end_turn"},
                       "usage": {"output_tokens": 5}}),
            ))
            .event(RawEvent::new(
                "message_stop",
                json!({"type": "message_stop"}),
            ))
    }

    /// Delay before the call returns its stream or its failure.
    #[must_use]
    pub fn header_delay(mut self, delay: Duration) -> Self {
        self.header_delay = delay;
        self
    }

    /// Appends an event that follows the previous one at once.
    #[must_use]
    pub fn event(self, event: RawEvent) -> Self {
        self.step(Duration::ZERO, Ok(event))
    }

    /// Appends an event that follows the previous one after `delay`.
    #[must_use]
    pub fn event_after(self, delay: Duration, event: RawEvent) -> Self {
        self.step(delay, Ok(event))
    }

    /// Appends a failure that ends the stream.
    #[must_use]
    pub fn fail(self, failure: ModelFailure) -> Self {
        self.step(Duration::ZERO, Err(failure))
    }

    fn step(mut self, delay: Duration, item: Result<RawEvent, ModelFailure>) -> Self {
        match &mut self.outcome {
            Outcome::Stream(steps) => steps.push(Step { delay, item }),
            Outcome::Failure(_) => {
                self.outcome = Outcome::Stream(vec![Step { delay, item }]);
            }
        }
        self
    }
}

#[derive(Debug, Default)]
struct State {
    turns: VecDeque<Turn>,
    requests: Vec<ModelRequest>,
}

/// The mocked model client: scripted turns, recorded requests. Clones share their state.
///
/// # Examples
///
/// ```
/// use oxigent_model::mock::{MockModelClient, Turn};
///
/// let mock = MockModelClient::new();
/// mock.push(Turn::text("claude-opus-5-5", "Hello"));
/// assert_eq!(mock.remaining(), 1);
/// ```
#[derive(Debug, Clone, Default)]
pub struct MockModelClient {
    state: Arc<Mutex<State>>,
}

impl MockModelClient {
    /// A client with no scripted turn.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        // A panic in another test thread must not hide the script.
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Appends a turn to the script.
    pub fn push(&self, turn: Turn) {
        self.state().turns.push_back(turn);
    }

    /// Every request received so far, in order.
    #[must_use]
    pub fn requests(&self) -> Vec<ModelRequest> {
        self.state().requests.clone()
    }

    /// Scripted turns not served yet.
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.state().turns.len()
    }
}

impl ModelClient for MockModelClient {
    fn send(
        &self,
        request: ModelRequest,
        cancel: CancellationToken,
    ) -> BoxFuture<'_, Result<EventStream, ModelFailure>> {
        Box::pin(async move {
            let turn = {
                let mut state = self.state();
                state.requests.push(request);
                if cancel.is_cancelled() {
                    return Err(ModelFailure::Cancelled);
                }
                state.turns.pop_front()
            };
            let Some(turn) = turn else {
                return Err(ModelFailure::Unparseable {
                    message: "mock model client: no scripted turn left".to_owned(),
                });
            };
            if cancel.is_cancelled() {
                return Err(ModelFailure::Cancelled);
            }
            // A zero delay is no timer: a zero-length sleep still waits for the next timer tick
            // (about 15.6 ms on Windows), which would dominate the C001-NFR-001 benchmark.
            if !turn.header_delay.is_zero() {
                tokio::select! {
                    biased;
                    () = cancel.cancelled() => return Err(ModelFailure::Cancelled),
                    () = tokio::time::sleep(turn.header_delay) => {}
                }
            }
            match turn.outcome {
                Outcome::Failure(failure) => Err(failure),
                Outcome::Stream(steps) => Ok(event_stream(steps, cancel)),
            }
        })
    }
}

fn event_stream(steps: Vec<Step>, cancel: CancellationToken) -> EventStream {
    let state = (VecDeque::from(steps), cancel, false);
    Box::pin(stream::unfold(
        state,
        |(mut steps, cancel, done)| async move {
            if done {
                return None;
            }
            let step = steps.pop_front()?;
            if cancel.is_cancelled() {
                return Some((Err(ModelFailure::Cancelled), (steps, cancel, true)));
            }
            if !step.delay.is_zero() {
                tokio::select! {
                    biased;
                    () = cancel.cancelled() => {
                        return Some((Err(ModelFailure::Cancelled), (steps, cancel, true)));
                    }
                    () = tokio::time::sleep(step.delay) => {}
                }
            }
            let ends = step.item.is_err();
            Some((step.item, (steps, cancel, ends)))
        },
    ))
}
