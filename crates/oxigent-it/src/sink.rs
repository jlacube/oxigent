//! Recording diagnostic sink (C001-T-021): captures every record, at every level the session
//! passes, for assertions and the canary test of C001-DOD-016.

use std::sync::{Arc, Mutex, PoisonError};

use oxigent::{Diagnostic, DiagnosticLevel, DiagnosticSink};

/// A sink that keeps every record it receives. Clones share the records.
///
/// # Examples
///
/// ```
/// use oxigent::{Diagnostic, DiagnosticLevel, DiagnosticSink};
/// use oxigent_it::sink::RecordingSink;
///
/// let sink = RecordingSink::new();
/// sink.record(&Diagnostic::new(DiagnosticLevel::Warning, "no price for gw/x"));
/// assert_eq!(sink.messages(), ["no price for gw/x"]);
/// ```
#[derive(Debug, Clone, Default)]
pub struct RecordingSink {
    records: Arc<Mutex<Vec<Diagnostic>>>,
}

impl RecordingSink {
    /// An empty sink.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Every record received, in order.
    #[must_use]
    pub fn records(&self) -> Vec<Diagnostic> {
        self.records
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The messages of every record, in order.
    #[must_use]
    pub fn messages(&self) -> Vec<String> {
        self.records().into_iter().map(|d| d.message).collect()
    }

    /// The records at `level`.
    #[must_use]
    pub fn at(&self, level: DiagnosticLevel) -> Vec<Diagnostic> {
        self.records()
            .into_iter()
            .filter(|d| d.level == level)
            .collect()
    }

    /// Whether any record's text contains `needle`: the canary check of C001-DOD-016 asserts it
    /// is false for every secret.
    #[must_use]
    pub fn contains(&self, needle: &str) -> bool {
        self.records().iter().any(|d| {
            d.message.contains(needle) || d.code.as_deref().is_some_and(|c| c.contains(needle))
        })
    }
}

impl DiagnosticSink for RecordingSink {
    fn record(&self, diagnostic: &Diagnostic) {
        self.records
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(diagnostic.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sink_captures_all_levels_in_order() {
        let sink = RecordingSink::new();
        let shared = sink.clone();
        for (level, text) in [
            (DiagnosticLevel::Error, "e"),
            (DiagnosticLevel::Warning, "w"),
            (DiagnosticLevel::Info, "i"),
            (DiagnosticLevel::Debug, "d"),
            (DiagnosticLevel::Trace, "t"),
        ] {
            shared.record(&Diagnostic::new(level, text));
        }
        assert_eq!(sink.messages(), ["e", "w", "i", "d", "t"]);
        assert_eq!(sink.at(DiagnosticLevel::Debug).len(), 1);
        assert!(sink.contains("w"));
        assert!(!sink.contains("sk-ant-canary"));
    }
}
