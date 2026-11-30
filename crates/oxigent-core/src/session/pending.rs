//! The shared control state of a `Client` session: pending user inputs (C001-REQ-0111 to
//! C001-REQ-0114; C001-T-028) and the interrupt, cancel and close controls (C001-IF-001 §14,
//! C001-REQ-0137 to C001-REQ-0143, C001-REQ-0154; C001-T-030).
//!
//! `send` never waits for the running turn: it queues the input and returns its ID. The session
//! task takes queued inputs at each request boundary of the running turn (C001-REQ-0112), or,
//! when idle, starts a turn with every queued input (C001-REQ-0111, C001-REQ-0113). Inputs keep
//! the order in which `send` queued them.
//!
//! The running turn registers its cancellation token here, so `interrupt` can cancel it and wait
//! for the turn to end. `close` interrupts the running turn and discards queued inputs; `cancel`
//! cancels the session token, which stops everything without a result.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

use oxigent_protocol::MessageId;
use serde_json::Value;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;

/// One queued user message.
#[derive(Debug, Clone)]
pub struct Input {
    /// Its message ID, listed in the result of the turn that delivers it (C001-REQ-0114).
    pub id: MessageId,
    /// Its Messages API content blocks.
    pub content: Vec<Value>,
}

#[derive(Debug, Default)]
struct State {
    inputs: VecDeque<Input>,
    /// `close` was called: no further input is taken, queued inputs were discarded.
    closing: bool,
    /// `cancel` was called.
    cancelled: bool,
    /// The session task has ended.
    ended: bool,
    /// The token of the running turn, while one runs.
    turn: Option<CancellationToken>,
    /// Incremented each time a turn ends.
    turns_ended: u64,
}

/// The state shared by the session handles and the session task.
#[derive(Debug)]
pub struct Pending {
    state: Mutex<State>,
    changed: Notify,
    turn_ended: Notify,
    ended: Notify,
    session: CancellationToken,
}

impl Default for Pending {
    fn default() -> Self {
        Self::new(CancellationToken::new())
    }
}

/// The session is closed, cancelled or has ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refused;

impl Pending {
    /// Control state around the session token `session`.
    #[must_use]
    pub fn new(session: CancellationToken) -> Self {
        Self {
            state: Mutex::new(State::default()),
            changed: Notify::new(),
            turn_ended: Notify::new(),
            ended: Notify::new(),
            session,
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        // The critical sections cannot panic; a poisoned lock still holds usable state.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The session token: cancelled by `cancel`, by dropping the stream or the last handle.
    #[must_use]
    pub fn session_token(&self) -> &CancellationToken {
        &self.session
    }

    /// Queues an input, unless the session is closing, cancelled or has ended.
    ///
    /// # Errors
    ///
    /// [`Refused`] after `close` or `cancel`, or once the session task has ended.
    pub fn push(&self, input: Input) -> Result<(), Refused> {
        {
            let mut state = self.lock();
            if state.closing || state.cancelled || state.ended {
                return Err(Refused);
            }
            state.inputs.push_back(input);
        }
        self.changed.notify_one();
        Ok(())
    }

    /// Takes every queued input, in order.
    pub fn take_all(&self) -> Vec<Input> {
        self.lock().inputs.drain(..).collect()
    }

    /// Records the token of the turn that starts.
    pub fn begin_turn(&self, token: CancellationToken) {
        self.lock().turn = Some(token);
    }

    /// Records that the running turn has ended (its result emitted) and wakes `interrupt`.
    pub fn end_turn(&self) {
        {
            let mut state = self.lock();
            state.turn = None;
            state.turns_ended += 1;
        }
        self.turn_ended.notify_waiters();
    }

    /// Interrupts the running turn and waits until it has ended; returns at once when idle
    /// (C001-REQ-0137, C001-REQ-0139).
    ///
    /// # Errors
    ///
    /// [`Refused`] after `close` or `cancel`, or once the session task has ended
    /// (C001-REQ-0143).
    pub async fn interrupt(&self) -> Result<(), Refused> {
        let seen = {
            let state = self.lock();
            if state.closing || state.cancelled || state.ended {
                return Err(Refused);
            }
            match &state.turn {
                Some(token) => {
                    token.cancel();
                    state.turns_ended
                }
                None => return Ok(()),
            }
        };
        loop {
            let notified = self.turn_ended.notified();
            {
                let state = self.lock();
                if state.turns_ended > seen || state.ended {
                    return Ok(());
                }
            }
            notified.await;
        }
    }

    /// Closes the session: new inputs are refused, queued ones discarded and the running turn
    /// interrupted; the session task then ends (C001-REQ-0142).
    pub fn close(&self) {
        {
            let mut state = self.lock();
            state.closing = true;
            state.inputs.clear();
            if let Some(token) = &state.turn {
                token.cancel();
            }
        }
        self.changed.notify_one();
    }

    /// Cancels the session: everything stops without a result (C001-REQ-0140).
    pub fn cancel(&self) {
        {
            let mut state = self.lock();
            state.cancelled = true;
            state.inputs.clear();
        }
        self.session.cancel();
        self.changed.notify_one();
    }

    /// Whether `close` or `cancel` was called.
    pub fn is_closing(&self) -> bool {
        let state = self.lock();
        state.closing || state.cancelled
    }

    /// Marks the session task as ended and wakes every waiter.
    pub fn end(&self) {
        {
            let mut state = self.lock();
            state.ended = true;
            state.inputs.clear();
            state.turn = None;
        }
        self.ended.notify_waiters();
        self.turn_ended.notify_waiters();
    }

    /// Completes once the session task has ended.
    pub async fn wait_ended(&self) {
        loop {
            let notified = self.ended.notified();
            if self.lock().ended {
                return;
            }
            notified.await;
        }
    }

    /// Waits for queued inputs while idle: returns them all, or `None` once the session is
    /// closing, cancelled or ended with nothing queued.
    pub async fn wait_inputs(&self) -> Option<Vec<Input>> {
        loop {
            let notified = self.changed.notified();
            {
                let mut state = self.lock();
                if !state.inputs.is_empty() {
                    return Some(state.inputs.drain(..).collect());
                }
                if state.closing || state.cancelled || state.ended {
                    return None;
                }
            }
            notified.await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Arc;

    fn input(text: &str) -> Input {
        Input {
            id: MessageId::new_random(),
            content: vec![json!({"type": "text", "text": text})],
        }
    }

    #[tokio::test]
    async fn pending_inputs_keep_their_order_and_close_discards_them() {
        let pending = Pending::default();
        pending.push(input("M1")).expect("queued");
        pending.push(input("M2")).expect("queued");
        let taken = pending.wait_inputs().await.expect("inputs");
        let texts: Vec<_> = taken.iter().map(|i| i.content[0]["text"].clone()).collect();
        assert_eq!(texts, ["M1", "M2"]);
        pending.push(input("M3")).expect("queued");
        pending.close();
        assert_eq!(pending.push(input("late")), Err(Refused));
        assert!(
            pending.wait_inputs().await.is_none(),
            "queued inputs were discarded"
        );
        assert_eq!(pending.interrupt().await, Err(Refused));
        pending.end();
        pending.wait_ended().await;
    }

    #[tokio::test]
    async fn pending_wait_wakes_on_a_push_from_another_task() {
        let pending = Arc::new(Pending::default());
        let other = Arc::clone(&pending);
        let waiter = tokio::spawn(async move { other.wait_inputs().await });
        tokio::task::yield_now().await;
        pending.push(input("late")).expect("queued");
        assert_eq!(waiter.await.expect("joined").map(|v| v.len()), Some(1));
    }

    #[tokio::test]
    async fn pending_interrupt_cancels_the_turn_and_waits_for_its_end() {
        let pending = Arc::new(Pending::default());
        assert_eq!(pending.interrupt().await, Ok(()), "idle: a no-op");
        let token = CancellationToken::new();
        pending.begin_turn(token.clone());
        let other = Arc::clone(&pending);
        let interrupt = tokio::spawn(async move { other.interrupt().await });
        token.cancelled().await;
        assert!(!interrupt.is_finished());
        pending.end_turn();
        assert_eq!(interrupt.await.expect("joined"), Ok(()));
    }

    #[tokio::test]
    async fn pending_cancel_cancels_the_session_token_and_refuses_use() {
        let pending = Pending::default();
        pending.cancel();
        assert!(pending.session_token().is_cancelled());
        assert_eq!(pending.push(input("x")), Err(Refused));
        assert_eq!(pending.interrupt().await, Err(Refused));
    }
}
