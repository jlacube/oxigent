//! System prompt assembly (C001-REQ-1101 to C001-REQ-1106).
//!
//! A custom string is sent unchanged; the preset prompt is followed by the appended text, if any,
//! and the environment block; with no option the base prompt is sent. The preset and base texts
//! are the runtime's own, written from scratch (C001-NG-04, C001-CON-07), versioned by the header
//! line of their files, which is not sent. The prompt is built once per session and recorded in
//! the transcript with the digest of its configuration: a resumed session whose configuration is
//! unchanged reuses the recorded text (C001-REQ-1105).

use super::environment::Environment;
use crate::store::key::fnv1a64;

/// The base prompt file, header line included.
const BASE_FILE: &str = include_str!("../../prompts/base.md");
/// The preset prompt file, header line included.
const PRESET_FILE: &str = include_str!("../../prompts/preset.md");

/// The version identifier of the base prompt.
pub const BASE_VERSION: &str = "base/1";
/// The version identifier of the preset prompt.
pub const PRESET_VERSION: &str = "preset/1";

/// The text of a prompt file: everything after its header line, without the final newline.
fn body(file: &'static str) -> &'static str {
    let after = file.split_once('\n').map_or("", |(_, rest)| rest);
    after.strip_suffix('\n').unwrap_or(after)
}

/// The header line of a prompt file, which names its version.
#[must_use]
pub fn header(preset: bool) -> &'static str {
    let file = if preset { PRESET_FILE } else { BASE_FILE };
    file.lines().next().unwrap_or("")
}

/// The base prompt: instructions on tool use only (C001-REQ-1104).
#[must_use]
pub fn base_text() -> &'static str {
    body(BASE_FILE)
}

/// The preset prompt, before the appended text and the environment block (C001-REQ-1102).
#[must_use]
pub fn preset_text() -> &'static str {
    body(PRESET_FILE)
}

/// The system prompt configuration of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptConfig {
    /// No option: the base prompt.
    Base,
    /// The preset, with optional appended text.
    Preset {
        /// The appended text.
        append: Option<String>,
    },
    /// A custom string, sent unchanged.
    Custom(String),
}

impl PromptConfig {
    /// The lowercase hex digest of the configuration, recorded with the prompt: a change of it on
    /// resume builds a new prompt (C001-REQ-1105). The environment block is no part of it.
    #[must_use]
    pub fn digest(&self) -> String {
        let canonical = match self {
            Self::Base => format!("base\0{BASE_VERSION}"),
            Self::Preset { append: None } => format!("preset\0{PRESET_VERSION}\0none"),
            Self::Preset { append: Some(text) } => {
                format!("preset\0{PRESET_VERSION}\0append\0{text}")
            }
            Self::Custom(text) => format!("custom\0{text}"),
        };
        format!("{:016x}", fnv1a64(canonical.as_bytes()))
    }

    /// The prompt text; `environment` is called for the preset only, the one prompt that ends
    /// with the environment block.
    #[must_use]
    pub fn build(&self, environment: impl FnOnce() -> Environment) -> String {
        match self {
            Self::Base => base_text().to_owned(),
            Self::Custom(text) => text.clone(),
            Self::Preset { append } => {
                let mut text = preset_text().to_owned();
                if let Some(append) = append {
                    text.push_str("\n\n");
                    text.push_str(append);
                }
                text.push_str("\n\n");
                text.push_str(&environment().block());
                text
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_headers_name_the_versions() {
        assert!(header(true).contains("preset, version 1"));
        assert!(header(false).contains("base, version 1"));
        assert!(!preset_text().contains("oxigent prompt:"));
        assert!(!base_text().ends_with('\n'));
    }

    #[test]
    fn digests_follow_the_configuration_only() {
        let a = PromptConfig::Preset {
            append: Some("Rule A".into()),
        };
        let b = PromptConfig::Preset {
            append: Some("Rule B".into()),
        };
        assert_ne!(a.digest(), b.digest());
        assert_eq!(a.digest(), a.clone().digest());
        assert_ne!(
            PromptConfig::Base.digest(),
            PromptConfig::Preset { append: None }.digest()
        );
    }
}
