//! The prompts at the terminal (C001-IF-004 "Terminal input", "Terminal state"): the approval
//! prompt of the permission handler (C001-T-085) and the trust question (C001-T-086). Prompts,
//! approval and trust alike, are serialised: one at a time.
//!
//! Every prompt starts with the prompt preamble, in the order of "Terminal state" item 1: the
//! typed-ahead lines and the terminal's pending input are discarded (queue hook of C001-T-084,
//! discard of C001-T-083), the restore sequence is written when armed (C001-T-083), then the
//! ERR-CLI-009 notice when at least one line was discarded (C001-REQ-1244).

pub mod permission;
pub mod trust;

use std::io::Write;
use std::sync::{Mutex, PoisonError};

use crate::conversation::SharedLines;
use crate::escape::StderrText;
use crate::input::{Input, Prompts};
use crate::output::control_tracker::ControlTracker;
use crate::terminal::{self, StderrState};

/// What a prompt reads from and writes to. The standard-error writer, its terminal state and the
/// reader are injected, so tests drive a prompt with a writer capture and scripted lines.
pub struct PromptIo<R, W> {
    /// The reader shared with the conversation loop.
    lines: SharedLines<R>,
    /// Standard error.
    err: Mutex<W>,
    /// The terminal check and console mode of standard error.
    state: StderrState,
    /// Whether standard output has received a tracked control character.
    tracker: ControlTracker,
    /// One prompt at a time.
    serial: tokio::sync::Mutex<()>,
}

impl<R: Prompts + Send, W: Write + Send> PromptIo<R, W> {
    /// Prompts on `lines` and `err`.
    pub(crate) fn new(
        lines: SharedLines<R>,
        err: W,
        state: StderrState,
        tracker: ControlTracker,
    ) -> Self {
        Self {
            lines,
            err: Mutex::new(err),
            state,
            tracker,
            serial: tokio::sync::Mutex::new(()),
        }
    }

    /// Shows one prompt, alone: the preamble, then `text`, then the answer read.
    pub(crate) async fn ask(&self, text: &StderrText) -> Input {
        let _one = self.serial.lock().await;
        self.preamble().await;
        self.write(text);
        self.lines.answer().await
    }

    /// The prompt preamble (C001-REQ-1244; "Terminal state" item 1).
    async fn preamble(&self) {
        let discarded = self.lines.discard().await;
        let mut err = self.err.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = terminal::write_restore(self.tracker.armed(), self.state, &mut *err);
        if discarded > 0 {
            crate::write_err_to(&mut *err, &notice(discarded));
        }
    }

    /// Writes `text` on standard error.
    fn write(&self, text: &StderrText) {
        let mut err = self.err.lock().unwrap_or_else(PoisonError::into_inner);
        crate::write_err_to(&mut *err, text);
    }
}

/// `warning: discarded <n> line(s) typed during the turn` (ERR-CLI-009).
fn notice(discarded: usize) -> StderrText {
    let mut text = StderrText::fixed("warning: discarded ");
    text.push_value(&discarded.to_string());
    text.push_fixed(" line(s) typed during the turn\n");
    text
}
