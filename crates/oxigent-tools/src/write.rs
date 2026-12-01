//! The Write tool (C001-COMP-011; C001-T-057; C001-IF-012 §5, C001-IF-013).
//!
//! The content is written exactly, as UTF-8 without a byte-order mark, parent directories created
//! (C001-REQ-0414 to C001-REQ-0416), through a temporary file in the target directory renamed over
//! the target, so a failure leaves the file unchanged. U+FFFD is refused into an existing file that
//! is not valid UTF-8 (C001-REQ-0417). An existing file must have been read first, by the model
//! table's prior-read rule for the session's model (C001-REQ-0418, C001-REQ-0419); a written file
//! counts as read afterwards.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::seam::BoxFuture;
use oxigent_model::table::PriorRead;
use oxigent_protocol::{ToolErrorKind, ToolResultContent};
use serde_json::{Value, json};

use crate::read::resolve;
use crate::read_state::ReadState;

/// Whether a Read of a path would be approved without the callback (a dry run of the permission
/// engine, no prompt), for the relaxed prior-read rule.
pub type ReadApproved = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

/// The tool's description for the model.
pub const DESCRIPTION: &str = "Creates a file or replaces a whole file with the given content, \
creating missing parent directories. An existing file must be read with the Read tool first. Use \
the Edit tool to change part of a file.";

/// The tool's input schema (C001-IF-013).
#[must_use]
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "required": ["file_path", "content"],
        "properties": {
            "file_path": {"type": "string", "minLength": 1},
            "content": {"type": "string"}
        },
        "additionalProperties": false
    })
}

/// The prior-read rule of a session: the model table's value and the dry run of the engine.
#[derive(Clone)]
pub struct PriorReadRule {
    /// The model table's value for the session's model (`Required` for a model absent from it).
    pub rule: PriorRead,
    /// The dry run for the relaxed rule; without one, a Read is taken as needing approval.
    pub read_approved: Option<ReadApproved>,
}

impl std::fmt::Debug for PriorReadRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PriorReadRule")
            .field("rule", &self.rule)
            .finish_non_exhaustive()
    }
}

impl PriorReadRule {
    /// The strict rule.
    #[must_use]
    pub fn required() -> Self {
        Self {
            rule: PriorRead::Required,
            read_approved: None,
        }
    }

    /// `None` when `path`, an existing file, may be changed; else the read_required error text.
    #[must_use]
    pub fn check(&self, state: &ReadState, path: &Path) -> Option<String> {
        let ok = match (state.get(path), self.rule) {
            (Some(mark), _) => !mark.partial,
            (None, PriorRead::Required) => false,
            (None, PriorRead::Relaxed) => self.read_approved.as_ref().is_some_and(|f| f(path)),
        };
        (!ok).then(|| format!("Read {} before changing it.", path.display()))
    }
}

/// The Write tool of one session.
#[derive(Debug, Clone)]
pub struct WriteTool {
    state: Arc<ReadState>,
    prior: PriorReadRule,
}

impl WriteTool {
    /// The tool, with the session's read state and prior-read rule.
    #[must_use]
    pub fn new(state: Arc<ReadState>, prior: PriorReadRule) -> Self {
        Self { state, prior }
    }
}

impl ToolHandler for WriteTool {
    fn name(&self) -> &str {
        "Write"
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
            tokio::task::spawn_blocking(move || tool.write(&input, &ctx.cwd))
                .await
                .map_err(|e| e.to_string())
        })
    }
}

pub(crate) fn output(text: String, error_kind: Option<ToolErrorKind>) -> CallOutput {
    CallOutput {
        content: vec![ToolResultContent::Text { text }],
        is_error: error_kind.is_some(),
        error_kind,
    }
}

impl WriteTool {
    fn write(&self, input: &Value, cwd: &Path) -> CallOutput {
        let path = resolve(input["file_path"].as_str().unwrap_or_default(), cwd);
        let content = input["content"].as_str().unwrap_or_default();
        if path.is_dir() {
            return output(
                format!(
                    "{} is a directory; list it with the Glob tool or the Bash tool (ls).",
                    path.display()
                ),
                Some(ToolErrorKind::IsDirectory),
            );
        }
        if path.is_file() {
            if let Some(text) = self.prior.check(&self.state, &path) {
                return output(text, Some(ToolErrorKind::ReadRequired));
            }
            // C001-REQ-0417: U+FFFD only into a file that is valid UTF-8.
            if content.contains('\u{FFFD}')
                && std::fs::read(&path).is_ok_and(|bytes| std::str::from_utf8(&bytes).is_err())
            {
                return output(
                    "Refusing to write U+FFFD into a file that is not valid UTF-8.".to_owned(),
                    Some(ToolErrorKind::EncodingUnsupported),
                );
            }
        }
        if let Err(e) = write_atomic(&path, content.as_bytes()) {
            return output(
                format!("{} could not be written: {e}", path.display()),
                Some(ToolErrorKind::HandlerFailed),
            );
        }
        self.state.record(&path, content.as_bytes(), false);
        output(
            format!("Wrote {} bytes to {}.", content.len(), path.display()),
            None,
        )
    }
}

/// Writes `bytes` to `path` through a temporary file in its directory renamed over it, creating
/// missing parent directories.
///
/// # Errors
///
/// The I/O error of a step; the target is then unchanged.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let dir = path
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    std::fs::create_dir_all(&dir)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = dir.join(format!(
        ".{name}.oxigent-{}.tmp",
        oxigent_protocol::MessageId::new_random()
    ));
    if let Err(e) = std::fs::write(&tmp, bytes) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}
