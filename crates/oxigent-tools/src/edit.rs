//! The Edit tool (C001-COMP-011; C001-T-058; C001-IF-012 §6, C001-IF-013).
//!
//! Replaces the single exact occurrence of `old_string` (C001-REQ-0420), or every occurrence with
//! `replace_all` (C001-REQ-0421), matching Unicode scalar values exactly on the content on disk
//! at the time of the call. It refuses a string that is not found or occurs several times without
//! `replace_all`, equal strings, an empty `old_string` and a missing file (C001-REQ-0422 to
//! C001-REQ-0426); a file that is neither UTF-8 nor UTF-16 LE with a byte-order mark
//! (C001-REQ-0427); a UTF-16 LE file is written back in its encoding (C001-REQ-0428). The
//! prior-read rule is the Write tool's, with a single-file shell read counting as a read
//! (C001-REQ-0429 to C001-REQ-0431).

use std::path::Path;
use std::sync::Arc;

use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::seam::BoxFuture;
use oxigent_protocol::ToolErrorKind;
use serde_json::{Value, json};

use crate::read::resolve;
use crate::read_state::ReadState;
use crate::write::{PriorReadRule, output, write_atomic};

/// The tool's description for the model.
pub const DESCRIPTION: &str = "Replaces an exact string in a file: old_string must occur exactly \
once unless replace_all is set. The file must be read with the Read tool first. Use the Write tool \
to create a file or replace a whole file.";

/// The tool's input schema (C001-IF-013).
#[must_use]
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "required": ["file_path", "old_string", "new_string"],
        "properties": {
            "file_path": {"type": "string", "minLength": 1},
            "old_string": {"type": "string"},
            "new_string": {"type": "string"},
            "replace_all": {"type": "boolean"}
        },
        "additionalProperties": false
    })
}

/// The Edit tool of one session.
#[derive(Debug, Clone)]
pub struct EditTool {
    state: Arc<ReadState>,
    prior: PriorReadRule,
}

impl EditTool {
    /// The tool, with the session's read state and prior-read rule.
    #[must_use]
    pub fn new(state: Arc<ReadState>, prior: PriorReadRule) -> Self {
        Self { state, prior }
    }
}

impl ToolHandler for EditTool {
    fn name(&self) -> &str {
        "Edit"
    }

    fn read_only(&self) -> bool {
        false
    }

    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let tool = self.clone();
        Box::pin(async move {
            tokio::task::spawn_blocking(move || tool.edit(&input, &ctx.cwd))
                .await
                .map_err(|e| e.to_string())
        })
    }
}

/// The encodings Edit writes back.
enum Encoding {
    Utf8,
    Utf16Le,
}

impl EditTool {
    fn edit(&self, input: &Value, cwd: &Path) -> CallOutput {
        let path = resolve(input["file_path"].as_str().unwrap_or_default(), cwd);
        let old = input["old_string"].as_str().unwrap_or_default();
        let new = input["new_string"].as_str().unwrap_or_default();
        let replace_all = input["replace_all"].as_bool() == Some(true);
        if !path.is_file() {
            return output(
                format!("{} does not exist.", path.display()),
                Some(ToolErrorKind::NotFound),
            );
        }
        if old.is_empty() {
            return output(
                "old_string is empty; use the Write tool to create or replace a whole file."
                    .to_owned(),
                Some(ToolErrorKind::NoChange),
            );
        }
        if old == new {
            return output(
                "No change to make: old_string and new_string are equal.".to_owned(),
                Some(ToolErrorKind::NoChange),
            );
        }
        if let Some(text) = self.prior.check(&self.state, &path) {
            return output(text, Some(ToolErrorKind::ReadRequired));
        }
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) => {
                return output(
                    format!("{} could not be read: {e}", path.display()),
                    Some(ToolErrorKind::NotFound),
                );
            }
        };
        let Some((content, encoding)) = decode(&bytes) else {
            return output(
                format!(
                    "{} is not UTF-8 or UTF-16 LE with a byte-order mark.",
                    path.display()
                ),
                Some(ToolErrorKind::EncodingUnsupported),
            );
        };
        let count = content.matches(old).count();
        if count == 0 {
            return output(
                format!("old_string was not found in {}.", path.display()),
                Some(ToolErrorKind::NoMatch),
            );
        }
        if count > 1 && !replace_all {
            return output(
                format!(
                    "old_string occurs {count} times in {}; make it unique or set replace_all.",
                    path.display()
                ),
                Some(ToolErrorKind::AmbiguousMatch),
            );
        }
        let edited = content.replace(old, new);
        let out = match encoding {
            Encoding::Utf8 => edited.into_bytes(),
            Encoding::Utf16Le => {
                let mut b = vec![0xFF, 0xFE];
                for u in edited.encode_utf16() {
                    b.extend(u.to_le_bytes());
                }
                b
            }
        };
        if let Err(e) = write_atomic(&path, &out) {
            return output(
                format!("{} could not be written: {e}", path.display()),
                Some(ToolErrorKind::HandlerFailed),
            );
        }
        self.state.record(&path, &out, false);
        let noun = if count == 1 {
            "replacement"
        } else {
            "replacements"
        };
        output(format!("Made {count} {noun} in {}.", path.display()), None)
    }
}

/// The content of `bytes` and its encoding: UTF-8, or UTF-16 LE after its byte-order mark.
fn decode(bytes: &[u8]) -> Option<(String, Encoding)> {
    if let [0xFF, 0xFE, rest @ ..] = bytes {
        if rest.len() % 2 != 0 {
            return None;
        }
        let units: Vec<u16> = rest
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16(&units)
            .ok()
            .map(|s| (s, Encoding::Utf16Le));
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        return None;
    }
    String::from_utf8(bytes.to_vec())
        .ok()
        .map(|s| (s, Encoding::Utf8))
}
