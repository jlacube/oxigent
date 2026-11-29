//! Session and message identifiers (C001-IF-002 §2, C001-REQ-0120).
//!
//! Both identifiers are UUIDs of version 4 written in the lowercase hyphenated text form, for
//! example `0f8fad5b-d9cb-469f-a165-70867728950e`. The UUID implementation is hidden: the
//! identifiers are built only by [`SessionId::new_random`], [`MessageId::new_random`] or by
//! parsing their text form.

use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::BuildHasher;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::ProtocolError;
use crate::json::{FromJson, ToJson, serde_via_json};

/// The 128 bits of one identifier. Its `Debug` form is the UUID text form.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Inner(u128);

impl Inner {
    /// 128 bits unique in practice, with the UUID version 4 and variant bits set.
    ///
    /// Uniqueness matters, not secrecy: each half is a SipHash, under the randomly keyed
    /// [`RandomState`] of the standard library, of a process-wide counter, the time, the process
    /// ID and the thread ID.
    fn new_random() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let count = COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let process = std::process::id();
        let thread = std::thread::current().id();
        let half = |index: u8| RandomState::new().hash_one((index, count, nanos, process, thread));
        let bits = (u128::from(half(0)) << 64) | u128::from(half(1));
        // Version 4 in bits 76..80, variant 0b10 in bits 62..64 (RFC 9562 §4.1, §4.2).
        let bits = (bits & !(0xF_u128 << 76)) | (0x4_u128 << 76);
        let bits = (bits & !(0b11_u128 << 62)) | (0b10_u128 << 62);
        Self(bits)
    }

    /// Parses the lowercase hyphenated text form (`8-4-4-4-12` lowercase hexadecimal digits).
    fn parse(text: &str) -> Result<Self, IdParseError> {
        let error = || IdParseError {
            input: text.to_owned(),
        };
        let bytes = text.as_bytes();
        if bytes.len() != 36 {
            return Err(error());
        }
        let mut bits = 0_u128;
        for (index, &byte) in bytes.iter().enumerate() {
            if matches!(index, 8 | 13 | 18 | 23) {
                if byte != b'-' {
                    return Err(error());
                }
                continue;
            }
            let digit = match byte {
                b'0'..=b'9' => byte - b'0',
                b'a'..=b'f' => byte - b'a' + 10,
                _ => return Err(error()),
            };
            bits = (bits << 4) | u128::from(digit);
        }
        Ok(Self(bits))
    }
}

impl fmt::Display for Inner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bits = self.0;
        write!(
            f,
            "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
            bits >> 96,
            (bits >> 80) & 0xFFFF,
            (bits >> 64) & 0xFFFF,
            (bits >> 48) & 0xFFFF,
            bits & 0xFFFF_FFFF_FFFF
        )
    }
}

impl fmt::Debug for Inner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Session identifier: UUID version 4, lowercase hyphenated text form.
///
/// Every message of a session carries the session's identifier (C001-REQ-0120). The JSON form is
/// the text form.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::SessionId;
///
/// let id: SessionId = "0f8fad5b-d9cb-469f-a165-70867728950e".parse()?;
/// assert_eq!(id.to_string(), "0f8fad5b-d9cb-469f-a165-70867728950e");
/// assert_eq!(serde_json::to_string(&id)?, "\"0f8fad5b-d9cb-469f-a165-70867728950e\"");
/// assert_ne!(SessionId::new_random(), SessionId::new_random());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionId(Inner);

/// Message identifier, unique within a session (C001-REQ-0120).
///
/// Same text form as [`SessionId`]: UUID version 4, lowercase hyphenated.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::MessageId;
///
/// let id = MessageId::new_random();
/// let again: MessageId = id.to_string().parse()?;
/// assert_eq!(id, again);
/// # Ok::<(), oxigent_protocol::IdParseError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageId(Inner);

impl SessionId {
    /// A new random session identifier (UUID version 4).
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::SessionId;
    ///
    /// let text = SessionId::new_random().to_string();
    /// assert_eq!(text.len(), 36);
    /// assert_eq!(&text[14..15], "4");
    /// ```
    #[must_use]
    pub fn new_random() -> Self {
        Self(Inner::new_random())
    }
}

impl MessageId {
    /// A new random message identifier (UUID version 4).
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::MessageId;
    ///
    /// let text = MessageId::new_random().to_string();
    /// assert!(matches!(&text[19..20], "8" | "9" | "a" | "b"));
    /// ```
    #[must_use]
    pub fn new_random() -> Self {
        Self(Inner::new_random())
    }
}

impl FromStr for SessionId {
    type Err = IdParseError;

    /// Parses the lowercase hyphenated text form; any other text is an [`IdParseError`].
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Inner::parse(s).map(Self)
    }
}

impl FromStr for MessageId {
    type Err = IdParseError;

    /// Parses the lowercase hyphenated text form; any other text is an [`IdParseError`].
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Inner::parse(s).map(Self)
    }
}

impl fmt::Display for SessionId {
    /// Writes the lowercase hyphenated text form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Display for MessageId {
    /// Writes the lowercase hyphenated text form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Text that is not the lowercase hyphenated form of a UUID.
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{IdParseError, SessionId};
///
/// let error: IdParseError = "u1".parse::<SessionId>().unwrap_err();
/// assert_eq!(error.input, "u1");
/// assert!(error.to_string().contains("u1"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct IdParseError {
    /// The text that failed to parse.
    pub input: String,
}

impl fmt::Display for IdParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid identifier {:?}: expected a lowercase hyphenated UUID",
            self.input
        )
    }
}

impl std::error::Error for IdParseError {}

macro_rules! id_json {
    ($($ty:ty),+) => {$(
        impl ToJson for $ty {
            fn to_json_value(&self) -> Value {
                Value::String(self.to_string())
            }
        }

        impl FromJson for $ty {
            fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
                match value {
                    Value::String(text) => text
                        .parse()
                        .map_err(|e: IdParseError| ProtocolError::new(e.to_string())),
                    other => Err(ProtocolError::new(format!(
                        "expected a UUID string, found {}",
                        crate::json::kind(&other)
                    ))),
                }
            }
        }

        serde_via_json!($ty);
    )+};
}
id_json!(SessionId, MessageId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_and_parse_round_trip() {
        let text = "0f8fad5b-d9cb-469f-a165-70867728950e";
        let id: SessionId = text.parse().expect("valid");
        assert_eq!(id.to_string(), text);
        assert_eq!(format!("{id:?}"), format!("SessionId({text})"));
    }

    #[test]
    fn random_ids_are_version_4_and_distinct() {
        let mut seen = std::collections::HashSet::new();
        for _ in 0..10_000 {
            let id = MessageId::new_random();
            let text = id.to_string();
            assert_eq!(text.as_bytes()[14], b'4', "{text}");
            assert!(
                matches!(text.as_bytes()[19], b'8' | b'9' | b'a' | b'b'),
                "{text}"
            );
            assert_eq!(text.parse::<MessageId>().expect("parses"), id);
            assert!(seen.insert(id), "duplicate {text}");
        }
    }

    #[test]
    fn rejects_other_forms() {
        for text in [
            "",
            "u1",
            "0F8FAD5B-D9CB-469F-A165-70867728950E",
            "0f8fad5bd9cb469fa16570867728950e",
            "0f8fad5b-d9cb-469f-a165-70867728950",
            "0f8fad5b-d9cb-469f-a165-70867728950e0",
            "0f8fad5b+d9cb-469f-a165-70867728950e",
            "0f8fad5b-d9cb-469f-a165-70867728950g",
        ] {
            assert_eq!(
                text.parse::<SessionId>(),
                Err(IdParseError {
                    input: text.to_owned()
                })
            );
        }
    }

    #[test]
    fn json_form_is_the_text_form() {
        let id = SessionId::new_random();
        let json = serde_json::to_value(id).expect("serialises");
        assert_eq!(json, Value::String(id.to_string()));
        assert_eq!(
            serde_json::from_value::<SessionId>(json).expect("reads"),
            id
        );
        assert!(serde_json::from_value::<SessionId>(Value::from(1)).is_err());
    }
}
