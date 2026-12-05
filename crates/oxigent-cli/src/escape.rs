//! Escaping of untrusted text on standard error (C001-T-082; C001-IF-004 "Escaping of untrusted
//! text", C001-REQ-1242).
//!
//! Every control character (U+0000 to U+001F, U+007F to U+009F) and every bidirectional formatting
//! character (U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069) of a value becomes the
//! visible escape `\u{<hex>}` of `char::escape_unicode`. A line feed inside a value is escaped too;
//! line breaks of the layout come from fixed texts.
//!
//! [`StderrText`] is the only text the standard-error writer takes: it is built from the app's
//! fixed texts (`&'static str`) and escaped values, so a value cannot reach standard error raw.

/// True for a character the escape replaces.
pub fn is_escaped_char(c: char) -> bool {
    matches!(
        c,
        '\u{0}'..='\u{1f}'
            | '\u{7f}'..='\u{9f}'
            | '\u{61c}'
            | '\u{200e}'
            | '\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
    )
}

/// `value` with every escaped character replaced by `\u{<hex>}`.
pub fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        if is_escaped_char(c) {
            out.extend(c.escape_unicode());
        } else {
            out.push(c);
        }
    }
    out
}

/// Text for standard error: the app's fixed texts and escaped values only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StderrText(String);

impl StderrText {
    /// One of the app's fixed texts, written as it is.
    pub fn fixed(text: &'static str) -> Self {
        Self(text.to_owned())
    }

    /// A value, escaped.
    #[allow(
        dead_code,
        reason = "used by the tests; the reports of C001-T-087 build on it"
    )]
    pub fn value(value: &str) -> Self {
        Self(escape(value))
    }

    /// Appends a fixed text.
    pub fn push_fixed(&mut self, text: &'static str) {
        self.0.push_str(text);
    }

    /// Appends a value, escaped.
    pub fn push_value(&mut self, value: &str) {
        self.0.push_str(&escape(value));
    }

    /// Appends another standard-error text.
    #[allow(
        dead_code,
        reason = "used by the tests; the reports of C001-T-087 build on it"
    )]
    pub fn push(&mut self, other: StderrText) {
        self.0.push_str(&other.0);
    }

    /// The text to write.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
