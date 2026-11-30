//! The cancellation token tree of a session (C001-IF-001 §14; C001-T-030).
//!
//! - **Session token:** cancelled by `cancel` on a query or session, by dropping the message
//!   stream, or by dropping every handle (C001-REQ-0140, C001-REQ-0141). Nothing more is
//!   produced, not even a result message.
//! - **Turn token:** a child of the session token, made per turn and registered in the shared
//!   control state. `interrupt` and `close` cancel it: the turn ends with `aborted_streaming` or
//!   `aborted_tools` (C001-REQ-0137).
//! - **Call token:** a child of the turn token per tool call (`tools::dispatch`). When it fires,
//!   the handler's future is dropped after a short grace, without waiting for the handler
//!   (C001-CON-18).

use tokio::sync::mpsc;
use tokio_util::sync::{CancellationToken, DropGuard};

/// Cancels `session` when the receiving end of `output` is dropped. The watch stops when the
/// returned guard is dropped (when the session task returns), so the watcher's copy of the
/// sender never keeps the stream open.
#[must_use]
pub fn watch_stream<T: Send + 'static>(
    output: &mpsc::Sender<T>,
    session: &CancellationToken,
) -> DropGuard {
    let done = CancellationToken::new();
    let output = output.clone();
    let session = session.clone();
    let stop = done.clone();
    tokio::spawn(async move {
        tokio::select! {
            () = output.closed() => session.cancel(),
            () = session.cancelled() => {}
            () = stop.cancelled() => {}
        }
    });
    done.drop_guard()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cancel_dropping_the_receiver_cancels_the_session() {
        let (output, receiver) = mpsc::channel::<u8>(1);
        let session = CancellationToken::new();
        let _guard = watch_stream(&output, &session);
        drop(receiver);
        tokio::time::timeout(std::time::Duration::from_secs(5), session.cancelled())
            .await
            .expect("cancelled");
    }

    #[tokio::test]
    async fn cancel_the_watcher_releases_its_sender_when_the_guard_drops() {
        let (output, mut receiver) = mpsc::channel::<u8>(1);
        let session = CancellationToken::new();
        let guard = watch_stream(&output, &session);
        drop(guard);
        drop(output);
        let ended = tokio::time::timeout(std::time::Duration::from_secs(5), receiver.recv())
            .await
            .expect("in time");
        assert!(ended.is_none(), "every sender is gone");
        assert!(!session.is_cancelled());
    }
}
