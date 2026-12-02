//! The secondary-request ledger of a session (C001-T-065; C001-REQ-0627, C001-REQ-0624).
//!
//! WebFetch and WebSearch send secondary requests outside the agent loop. Each such response's
//! usage is pushed here; the session drains the ledger into the run's usage accumulator after
//! each tool batch and at the end of the turn, so tokens, per-model usage, web search requests
//! and the cost estimate include them. The ledger also numbers the turns, so a per-turn limit
//! (the 200 WebSearch requests of a turn) starts again in the next turn.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use oxigent_model::usage::ResponseUsage;

/// Shared between the session and the tools that send secondary requests.
#[derive(Debug, Default)]
pub struct SecondaryLedger {
    pending: Mutex<Vec<ResponseUsage>>,
    turn: AtomicU64,
    model: Mutex<Option<String>>,
}

impl SecondaryLedger {
    /// An empty ledger in turn 0.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records the usage of one secondary response.
    pub fn push(&self, usage: ResponseUsage) {
        self.pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(usage);
    }

    /// Takes the usage recorded since the last drain.
    #[must_use]
    pub fn drain(&self) -> Vec<ResponseUsage> {
        std::mem::take(&mut *self.pending.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Starts the next turn.
    pub fn start_turn(&self) {
        self.turn.fetch_add(1, Ordering::SeqCst);
    }

    /// Records the model ID of the latest agent-loop request.
    pub fn set_model(&self, model: &str) {
        *self.model.lock().unwrap_or_else(PoisonError::into_inner) = Some(model.to_owned());
    }

    /// The model ID of the latest agent-loop request, if one was sent.
    #[must_use]
    pub fn model(&self) -> Option<String> {
        self.model
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The number of the current turn.
    #[must_use]
    pub fn turn(&self) -> u64 {
        self.turn.load(Ordering::SeqCst)
    }
}
