//! Internal diagnostics dispatcher (C001-REQ-0151, C001-REQ-0152; C001-T-018).
//!
//! The one diagnostics mechanism of the runtime: records below the level threshold go to the
//! session's sink, and without a sink they go nowhere. Nothing is written to standard output,
//! standard error, a file or the network here (C001-REQ-0152), and there is no global state: each
//! session holds its own dispatcher. As a last guard, the text of every record is scrubbed of the
//! session's secrets before it reaches the sink (C001-INV-13, C001-NFR-003).

use std::fmt;
use std::sync::{Arc, PoisonError, RwLock};

use oxigent_protocol::{Diagnostic, DiagnosticCode, DiagnosticLevel, SessionId};

use crate::secret::Secret;

/// The sink of a session: the facade wraps the public `DiagnosticSink` into this.
pub type Sink = Arc<dyn Fn(&Diagnostic) + Send + Sync>;

/// The default threshold: warnings and errors (C001-IF-001 §12).
pub const DEFAULT_LEVEL: DiagnosticLevel = DiagnosticLevel::Warning;

/// A session's dispatcher; cheap to clone.
///
/// # Examples
///
/// ```
/// use std::sync::{Arc, Mutex};
/// use oxigent_core::diagnostics::Diagnostics;
/// use oxigent_protocol::{Diagnostic, DiagnosticLevel};
///
/// let seen = Arc::new(Mutex::new(Vec::new()));
/// let log = Arc::clone(&seen);
/// let diagnostics = Diagnostics::new(
///     Arc::new(move |d: &Diagnostic| log.lock().unwrap().push(d.message.clone())),
///     DiagnosticLevel::Warning,
/// );
/// diagnostics.emit(DiagnosticLevel::Warning, None, "kept");
/// diagnostics.emit(DiagnosticLevel::Debug, None, "below the threshold");
/// assert_eq!(*seen.lock().unwrap(), ["kept"]);
/// ```
#[derive(Clone)]
pub struct Diagnostics {
    sink: Option<Sink>,
    level: DiagnosticLevel,
    session_id: Option<SessionId>,
    /// Shared by every clone, and open to later values such as the key-helper key (C001-T-018).
    secrets: Arc<RwLock<Vec<Secret>>>,
}

impl fmt::Debug for Diagnostics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Diagnostics")
            .field("sink", &self.sink.is_some())
            .field("level", &self.level)
            .field("session_id", &self.session_id)
            .finish_non_exhaustive()
    }
}

impl Default for Diagnostics {
    fn default() -> Self {
        Self::disabled()
    }
}

impl Diagnostics {
    /// No sink: every record is dropped (C001-REQ-0152).
    #[must_use]
    pub fn disabled() -> Self {
        Self {
            sink: None,
            level: DEFAULT_LEVEL,
            session_id: None,
            secrets: Arc::default(),
        }
    }

    /// Records at `level` or more severe go to `sink`.
    #[must_use]
    pub fn new(sink: Sink, level: DiagnosticLevel) -> Self {
        Self {
            sink: Some(sink),
            level,
            session_id: None,
            secrets: Arc::default(),
        }
    }

    /// The same dispatcher, stamping records with `session_id`.
    #[must_use]
    pub fn for_session(mut self, session_id: SessionId) -> Self {
        self.session_id = Some(session_id);
        self
    }

    /// The same dispatcher, scrubbing these secrets from every record's text. The list is new:
    /// clones made from here on share it.
    #[must_use]
    pub fn with_secrets(mut self, secrets: Vec<Secret>) -> Self {
        self.secrets = Arc::new(RwLock::new(
            secrets.into_iter().filter(|s| !s.is_empty()).collect(),
        ));
        self
    }

    /// Adds `secret` to the list after it was built, for this dispatcher and every clone sharing
    /// its list: the key-helper key, known only once the helper ran (C001-T-018; C001-NFR-003).
    /// An empty value is ignored.
    pub fn add_secret(&self, secret: Secret) {
        if secret.is_empty() {
            return;
        }
        let mut secrets = self.secrets.write().unwrap_or_else(PoisonError::into_inner);
        if !secrets.iter().any(|s| s.expose() == secret.expose()) {
            secrets.push(secret);
        }
    }

    /// Whether a record at `level` would be delivered; lets callers skip building costly text.
    #[must_use]
    pub fn enabled(&self, level: DiagnosticLevel) -> bool {
        self.sink.is_some() && level <= self.level
    }

    /// Delivers `diagnostic` when it passes the threshold, with the session ID filled in and the
    /// session's secrets scrubbed from its text.
    pub fn record(&self, diagnostic: Diagnostic) {
        let Some(sink) = &self.sink else { return };
        if diagnostic.level > self.level {
            return;
        }
        let mut diagnostic = diagnostic;
        if diagnostic.session_id.is_none() {
            diagnostic.session_id = self.session_id;
        }
        {
            // The guard ends before the sink runs, so a sink may add a secret.
            let secrets = self.secrets.read().unwrap_or_else(PoisonError::into_inner);
            for secret in secrets.iter() {
                if diagnostic.message.contains(secret.expose()) {
                    diagnostic.message = diagnostic.message.replace(secret.expose(), "[redacted]");
                }
            }
        }
        sink(&diagnostic);
    }

    /// Builds and delivers a record.
    pub fn emit(
        &self,
        level: DiagnosticLevel,
        code: Option<DiagnosticCode>,
        message: impl Into<String>,
    ) {
        if !self.enabled(level) {
            return;
        }
        let mut diagnostic = Diagnostic::new(level, message);
        if let Some(code) = code {
            diagnostic = diagnostic.with_code(code);
        }
        self.record(diagnostic);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    fn capture(level: DiagnosticLevel) -> (Diagnostics, Arc<Mutex<Vec<Diagnostic>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&seen);
        let sink: Sink = Arc::new(move |d: &Diagnostic| log.lock().expect("lock").push(d.clone()));
        (Diagnostics::new(sink, level), seen)
    }

    #[test]
    fn diagnostics_records_carry_level_message_code_and_session() {
        let session = SessionId::new_random();
        let (diagnostics, seen) = capture(DiagnosticLevel::Warning);
        let diagnostics = diagnostics.for_session(session);
        diagnostics.emit(
            DiagnosticLevel::Warning,
            Some(DiagnosticCode::ModelPriceMissing),
            "no price for gw/x; its cost counts as 0 USD",
        );
        let records = seen.lock().expect("lock");
        assert_eq!(records.len(), 1);
        let record = &records[0];
        assert_eq!(record.level, DiagnosticLevel::Warning);
        assert_eq!(
            record.message,
            "no price for gw/x; its cost counts as 0 USD"
        );
        assert_eq!(record.code.as_deref(), Some("model.price_missing"));
        assert_eq!(record.session_id, Some(session));
    }

    #[test]
    fn diagnostics_level_threshold_filters_records() {
        let (diagnostics, seen) = capture(DiagnosticLevel::Info);
        for level in [
            DiagnosticLevel::Error,
            DiagnosticLevel::Warning,
            DiagnosticLevel::Info,
            DiagnosticLevel::Debug,
            DiagnosticLevel::Trace,
        ] {
            diagnostics.emit(level, None, format!("{level:?}"));
        }
        let messages: Vec<String> = seen
            .lock()
            .expect("lock")
            .iter()
            .map(|d| d.message.clone())
            .collect();
        assert_eq!(messages, ["Error", "Warning", "Info"]);
        assert!(diagnostics.enabled(DiagnosticLevel::Info));
        assert!(!diagnostics.enabled(DiagnosticLevel::Debug));
    }

    #[test]
    fn diagnostics_default_level_is_warning_and_no_sink_drops_everything() {
        let (diagnostics, seen) = capture(DEFAULT_LEVEL);
        diagnostics.emit(DiagnosticLevel::Info, None, "dropped");
        diagnostics.emit(DiagnosticLevel::Warning, None, "kept");
        assert_eq!(seen.lock().expect("lock").len(), 1);
        let none = Diagnostics::disabled();
        assert!(!none.enabled(DiagnosticLevel::Error));
        none.emit(DiagnosticLevel::Error, None, "goes nowhere");
        assert!(!format!("{none:?}").is_empty());
    }

    #[test]
    fn diagnostics_session_secrets_are_scrubbed_from_a_record() {
        let (diagnostics, seen) = capture(DiagnosticLevel::Trace);
        let diagnostics =
            diagnostics.with_secrets(vec![Secret::from("sk-ant-canary-123"), Secret::from("")]);
        diagnostics.emit(
            DiagnosticLevel::Debug,
            None,
            "header x-api-key: sk-ant-canary-123 rejected, retry with sk-ant-canary-123",
        );
        let message = seen.lock().expect("lock")[0].message.clone();
        assert_eq!(
            message,
            "header x-api-key: [redacted] rejected, retry with [redacted]"
        );
    }

    /// C001-T-018 O2 (cnd-0066, cnd-0070): a secret added after the list was built, such as the
    /// key-helper key, is scrubbed too, from every clone of the dispatcher, made before or after.
    #[test]
    fn diagnostics_a_secret_added_later_is_scrubbed_from_every_clone() {
        let (diagnostics, seen) = capture(DiagnosticLevel::Trace);
        let diagnostics = diagnostics.with_secrets(vec![Secret::from("sk-ant-first")]);
        let before = diagnostics.clone();
        diagnostics.add_secret(Secret::from("sk-ant-helper-canary"));
        diagnostics.add_secret(Secret::from(""));
        let after = diagnostics.clone();
        before.emit(
            DiagnosticLevel::Debug,
            None,
            "a sk-ant-helper-canary b sk-ant-first",
        );
        after.emit(DiagnosticLevel::Debug, None, "c sk-ant-helper-canary");
        let messages: Vec<String> = seen
            .lock()
            .expect("lock")
            .iter()
            .map(|d| d.message.clone())
            .collect();
        assert_eq!(messages, ["a [redacted] b [redacted]", "c [redacted]"]);
    }

    #[test]
    fn diagnostics_an_explicit_session_id_is_kept() {
        let (diagnostics, seen) = capture(DiagnosticLevel::Warning);
        let stamped = SessionId::new_random();
        let own = SessionId::new_random();
        diagnostics
            .for_session(stamped)
            .record(Diagnostic::new(DiagnosticLevel::Error, "x").with_session_id(own));
        assert_eq!(seen.lock().expect("lock")[0].session_id, Some(own));
    }
}
