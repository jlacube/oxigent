//! The control-character tracker of standard output (C001-T-083; C001-IF-004 "Terminal state",
//! C001-REQ-1248): once any character written to standard output is a control character other
//! than line feed and horizontal tab, the run owes the terminal the restore sequence.

/// True for U+0000 to U+0008, U+000B to U+001F and U+007F to U+009F.
pub fn is_tracked(c: char) -> bool {
    matches!(c, '\u{0}'..='\u{8}' | '\u{b}'..='\u{1f}' | '\u{7f}'..='\u{9f}')
}

/// Records, for the run, whether standard output has received a tracked control character.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ControlTracker {
    armed: bool,
}

impl ControlTracker {
    /// Looks at text written to standard output.
    pub fn observe(&mut self, text: &str) {
        if !self.armed {
            self.armed = text.chars().any(is_tracked);
        }
    }

    /// True once a tracked control character was written; it stays true for the run.
    pub fn armed(&self) -> bool {
        self.armed
    }
}
