//! Diagnostics (C001-IF-001 §12, C001-REQ-0151, C001-REQ-0152).
//!
//! [`DiagnosticSink`] is the one diagnostics mechanism. Without a sink, records go nowhere: the
//! SDK writes nothing to standard output, standard error, files or the network on its own. The
//! default level is `Warning`; records hold no secret (C001-INV-13). Codes: `errors.md` §5.

use std::sync::Arc;

use oxigent_protocol::Diagnostic;

/// Receives the diagnostic records of a session (C001-REQ-0151). Called synchronously from
/// runtime tasks: it must not block.
///
/// Any `Fn(&Diagnostic) + Send + Sync + 'static` closure is a sink.
///
/// # Examples
///
/// ```
/// use std::sync::{Arc, Mutex};
/// use oxigent::{Diagnostic, DiagnosticLevel, DiagnosticSink};
///
/// let seen = Arc::new(Mutex::new(Vec::new()));
/// let log = Arc::clone(&seen);
/// let sink = move |d: &Diagnostic| log.lock().unwrap().push(d.message.clone());
/// sink.record(&Diagnostic::new(DiagnosticLevel::Warning, "hello"));
/// assert_eq!(*seen.lock().unwrap(), ["hello"]);
/// ```
pub trait DiagnosticSink: Send + Sync + 'static {
    /// Takes one record.
    fn record(&self, diagnostic: &Diagnostic);
}

impl<F> DiagnosticSink for F
where
    F: Fn(&Diagnostic) + Send + Sync + 'static,
{
    fn record(&self, diagnostic: &Diagnostic) {
        self(diagnostic);
    }
}

/// The runtime's form of a sink.
#[allow(dead_code)] // Used by the options builder of C001-T-027.
pub(crate) fn into_runtime_sink(sink: Arc<dyn DiagnosticSink>) -> oxigent_core::diagnostics::Sink {
    Arc::new(move |d: &Diagnostic| sink.record(d))
}

/// Forwards records as `tracing` events: target `oxigent`, fields `session_id` and `code`.
/// Available with the cargo feature `tracing`, which is not enabled by default.
#[cfg(feature = "tracing")]
#[derive(Debug, Clone, Copy, Default)]
pub struct TracingSink;

#[cfg(feature = "tracing")]
impl DiagnosticSink for TracingSink {
    fn record(&self, diagnostic: &Diagnostic) {
        use oxigent_protocol::DiagnosticLevel;
        let session_id = diagnostic.session_id.map(|s| s.to_string());
        let session_id = session_id.as_deref().unwrap_or("");
        let code = diagnostic.code.as_deref().unwrap_or("");
        let message = diagnostic.message.as_str();
        match diagnostic.level {
            DiagnosticLevel::Error => {
                tracing::error!(target: "oxigent", session_id, code, "{message}");
            }
            DiagnosticLevel::Warning => {
                tracing::warn!(target: "oxigent", session_id, code, "{message}");
            }
            DiagnosticLevel::Info => {
                tracing::info!(target: "oxigent", session_id, code, "{message}");
            }
            DiagnosticLevel::Debug => {
                tracing::debug!(target: "oxigent", session_id, code, "{message}");
            }
            _ => tracing::trace!(target: "oxigent", session_id, code, "{message}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use oxigent_protocol::{DiagnosticLevel, SessionId};

    use super::*;

    #[test]
    fn diagnostics_a_closure_sink_reaches_the_runtime_dispatcher() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&seen);
        let sink: Arc<dyn DiagnosticSink> =
            Arc::new(move |d: &Diagnostic| log.lock().expect("lock").push(d.clone()));
        let session = SessionId::new_random();
        let dispatcher = oxigent_core::diagnostics::Diagnostics::new(
            into_runtime_sink(sink),
            DiagnosticLevel::Warning,
        )
        .for_session(session);
        dispatcher.emit(DiagnosticLevel::Warning, None, "routed");
        dispatcher.emit(DiagnosticLevel::Debug, None, "filtered");
        let records = seen.lock().expect("lock");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].message, "routed");
        assert_eq!(records[0].session_id, Some(session));
    }

    #[test]
    fn diagnostics_sink_is_send_sync_static() {
        fn assert_sink<S: DiagnosticSink>(_: &S) {}
        let closure = |_: &Diagnostic| {};
        assert_sink(&closure);
        #[cfg(feature = "tracing")]
        assert_sink(&TracingSink);
    }
}
