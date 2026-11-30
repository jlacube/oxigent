//! Secret strings (C001-IF-001 §5, C001-NFR-003; C001-T-017).
//!
//! API keys, bearer tokens, key-helper output and `env` values travel as [`Secret`]: `Debug` and
//! `Display` print `[redacted]`, and the bytes are overwritten with zeros when the value is
//! dropped (without `unsafe`, so only the buffer the secret owns is cleared).

use std::fmt;

/// A secret string whose formatting is redacted.
///
/// # Examples
///
/// ```
/// use oxigent_core::secret::Secret;
///
/// let key = Secret::from("sk-ant-api03-secret");
/// assert_eq!(format!("{key}"), "[redacted]");
/// assert_eq!(format!("{key:?}"), "[redacted]");
/// assert_eq!(key.expose(), "sk-ant-api03-secret");
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct Secret {
    // Always valid UTF-8: built only from `String` or `&str`.
    bytes: Vec<u8>,
}

impl Secret {
    /// The secret text, for the one place that must send it.
    #[must_use]
    pub fn expose(&self) -> &str {
        std::str::from_utf8(&self.bytes).unwrap_or_default()
    }

    /// Whether the secret is the empty string (which counts as not set, C001-REQ-0203).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

impl From<String> for Secret {
    fn from(s: String) -> Self {
        Self {
            bytes: s.into_bytes(),
        }
    }
}

impl From<&str> for Secret {
    fn from(s: &str) -> Self {
        Self::from(s.to_owned())
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        self.bytes.fill(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_is_redacted_in_debug_and_display() {
        let secret = Secret::from(String::from("canary-7f3a"));
        for shown in [
            format!("{secret}"),
            format!("{secret:?}"),
            format!("{secret:#?}"),
            format!("{:?}", Some(secret.clone())),
            format!("{:?}", vec![secret.clone()]),
        ] {
            assert!(!shown.contains("canary"), "{shown}");
        }
        assert_eq!(secret.expose(), "canary-7f3a");
        assert!(!secret.is_empty());
        assert!(Secret::from("").is_empty());
    }
}
