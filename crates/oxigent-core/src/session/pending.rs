//! Pending user inputs of a `Client` session (C001-REQ-0111 to C001-REQ-0114; C001-T-028).
//!
//! `send` never waits for the running turn: it queues the input and returns its ID. The session
//! task takes queued inputs at each request boundary of the running turn (C001-REQ-0112), or,
//! when idle, starts a turn with every queued input (C001-REQ-0111, C001-REQ-0113). Inputs keep
//! the order in which `send` queued them.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

use oxigent_protocol::MessageId;
use serde_json::Value;
use tokio::sync::Notify;

/// One queued user message.
#[derive(Debug, Clone)]
pub struct Input {
    /// Its message ID, listed in the result of the turn that delivers it (C001-REQ-0114).
    pub id: MessageId,
    /// Its Messages API content blocks.
    pub content: Vec<Value>,
}

#[derive(Debug, Default)]
struct Queue {
    inputs: VecDeque<Input>,
    /// `close` was called: no further input is taken.
    closing: bool,
    /// The session task has ended.
    ended: bool,
}

/// The queue shared by the session handles and the session task.
#[derive(Debug, Default)]
pub struct Pending {
    queue: Mutex<Queue>,
    changed: Notify,
    ended: Notify,
}

/// Why an input was not queued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refused;

impl Pending {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        // The critical sections cannot panic; a poisoned lock still holds a usable queue.
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Queues an input, unless the session is closing or has ended.
    ///
    /// # Errors
    ///
    /// [`Refused`] after `close` or once the session task has ended.
    pub fn push(&self, input: Input) -> Result<(), Refused> {
        {
            let mut queue = self.lock();
            if queue.closing || queue.ended {
                return Err(Refused);
            }
            queue.inputs.push_back(input);
        }
        self.changed.notify_one();
        Ok(())
    }

    /// Takes every queued input, in order.
    pub fn take_all(&self) -> Vec<Input> {
        self.lock().inputs.drain(..).collect()
    }

    /// Marks the session as closing: inputs already queued still run, new ones are refused.
    pub fn close(&self) {
        self.lock().closing = true;
        self.changed.notify_one();
    }

    /// Whether `close` was called.
    pub fn is_closing(&self) -> bool {
        self.lock().closing
    }

    /// Marks the session task as ended and wakes every `wait_ended`.
    pub fn end(&self) {
        {
            let mut queue = self.lock();
            queue.ended = true;
            queue.inputs.clear();
        }
        self.ended.notify_waiters();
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
    /// closing with nothing queued.
    pub async fn wait_inputs(&self) -> Option<Vec<Input>> {
        loop {
            let notified = self.changed.notified();
            {
                let mut queue = self.lock();
                if !queue.inputs.is_empty() {
                    return Some(queue.inputs.drain(..).collect());
                }
                if queue.closing || queue.ended {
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

    fn input(text: &str) -> Input {
        Input {
            id: MessageId::new_random(),
            content: vec![json!({"type": "text", "text": text})],
        }
    }

    #[tokio::test]
    async fn pending_inputs_keep_their_order_and_close_refuses_new_ones() {
        let pending = Pending::default();
        pending.push(input("M1")).expect("queued");
        pending.push(input("M2")).expect("queued");
        let taken = pending.wait_inputs().await.expect("inputs");
        let texts: Vec<_> = taken.iter().map(|i| i.content[0]["text"].clone()).collect();
        assert_eq!(texts, ["M1", "M2"]);
        pending.push(input("M3")).expect("queued");
        pending.close();
        assert_eq!(pending.push(input("late")), Err(Refused));
        assert_eq!(pending.wait_inputs().await.map(|v| v.len()), Some(1));
        assert!(pending.wait_inputs().await.is_none());
        pending.end();
        pending.wait_ended().await;
    }

    #[tokio::test]
    async fn pending_wait_wakes_on_a_push_from_another_task() {
        let pending = std::sync::Arc::new(Pending::default());
        let other = std::sync::Arc::clone(&pending);
        let waiter = tokio::spawn(async move { other.wait_inputs().await });
        tokio::task::yield_now().await;
        pending.push(input("late")).expect("queued");
        assert_eq!(waiter.await.expect("joined").map(|v| v.len()), Some(1));
    }
}
