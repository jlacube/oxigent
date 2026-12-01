//! The Glob tool (C001-COMP-011; C001-T-059; C001-IF-012 §7, C001-IF-013; C001-ADR-006 items 2,
//! 4, 5).
//!
//! Patterns (`*`, `?`, `[…]`, `**`, `{a,b}`) match paths relative to the search root `path`,
//! default the working directory (C001-REQ-0432), with `literal_separator` and `backslash_escape`
//! set. The walk uses no ignore files and includes hidden entries (C001-REQ-0435) and does not
//! follow links. Results are absolute paths, most recently modified first, ties by path
//! (C001-REQ-0433), at most 100 with a truncation line (C001-REQ-0434); files a Read deny rule
//! matches are omitted (C001-REQ-0747). A NUL byte in `pattern` or `path` and a `path` that is no
//! existing directory are errors (C001-REQ-0436, C001-REQ-0437).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use globset::GlobBuilder;
use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::seam::BoxFuture;
use oxigent_protocol::ToolErrorKind;
use serde_json::{Value, json};

use crate::read::resolve;
use crate::write::output;

/// The most paths one result lists.
pub const CAP: usize = 100;

/// Whether a Read deny rule (or a read block) matches a path: such files are left out of Glob and
/// Grep results (C001-REQ-0747).
pub type ReadDenied = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

/// The tool's description for the model.
pub const DESCRIPTION: &str = "Finds files whose path matches a glob pattern (*, ?, [...], **, \
{a,b}) relative to path, by default the working directory. Returns absolute paths, most recently \
modified first, at most 100.";

/// The tool's input schema (C001-IF-013).
#[must_use]
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "required": ["pattern"],
        "properties": {
            "pattern": {"type": "string", "minLength": 1},
            "path": {"type": "string"}
        },
        "additionalProperties": false
    })
}

/// The Glob tool of one session.
#[derive(Clone)]
pub struct GlobTool {
    denied: Option<ReadDenied>,
}

impl std::fmt::Debug for GlobTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlobTool").finish_non_exhaustive()
    }
}

impl GlobTool {
    /// The tool; `denied` leaves out files a Read deny rule matches.
    #[must_use]
    pub fn new(denied: Option<ReadDenied>) -> Self {
        Self { denied }
    }
}

impl ToolHandler for GlobTool {
    fn name(&self) -> &str {
        "Glob"
    }

    fn read_only(&self) -> bool {
        true
    }

    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let tool = self.clone();
        Box::pin(async move {
            tokio::task::spawn_blocking(move || tool.glob(&input, &ctx.cwd))
                .await
                .map_err(|e| e.to_string())
        })
    }
}

/// The search root of a Glob or Grep call: `path` resolved against `cwd`, or `cwd`; an error text
/// for a NUL byte or a path that is no existing directory.
///
/// # Errors
///
/// The error result to return.
pub fn search_root(path: Option<&str>, cwd: &Path) -> Result<PathBuf, CallOutput> {
    let Some(path) = path else {
        return Ok(cwd.to_path_buf());
    };
    if path.contains('\0') {
        return Err(output(
            "Invalid pattern: the path holds a NUL byte".to_owned(),
            Some(ToolErrorKind::InvalidPattern),
        ));
    }
    let root = resolve(path, cwd);
    if root.is_dir() {
        Ok(root)
    } else {
        Err(output(
            format!("{} does not exist.", root.display()),
            Some(ToolErrorKind::NotFound),
        ))
    }
}

impl GlobTool {
    fn glob(&self, input: &Value, cwd: &Path) -> CallOutput {
        let pattern = input["pattern"].as_str().unwrap_or_default();
        if pattern.contains('\0') {
            return output(
                "Invalid pattern: the pattern holds a NUL byte".to_owned(),
                Some(ToolErrorKind::InvalidPattern),
            );
        }
        let root = match search_root(input["path"].as_str(), cwd) {
            Ok(root) => root,
            Err(out) => return out,
        };
        let matcher = match GlobBuilder::new(pattern)
            .literal_separator(true)
            .backslash_escape(true)
            .build()
        {
            Ok(glob) => glob.compile_matcher(),
            Err(e) => {
                return output(
                    format!("Invalid pattern: {e}"),
                    Some(ToolErrorKind::InvalidPattern),
                );
            }
        };
        let walk = ignore::WalkBuilder::new(&root)
            .standard_filters(false)
            .hidden(false)
            .follow_links(false)
            .build();
        let mut found: Vec<(SystemTime, PathBuf)> = Vec::new();
        for entry in walk.flatten() {
            if !entry.file_type().is_some_and(|t| t.is_file()) {
                continue;
            }
            let path = entry.path();
            let Ok(relative) = path.strip_prefix(&root) else {
                continue;
            };
            let relative = relative.to_string_lossy().replace('\\', "/");
            if !matcher.is_match(&relative) {
                continue;
            }
            if self.denied.as_ref().is_some_and(|denied| denied(path)) {
                continue;
            }
            let modified = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            found.push((modified, path.to_path_buf()));
        }
        found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        if found.is_empty() {
            return output("No files found.".to_owned(), None);
        }
        let total = found.len();
        let mut text: String = found
            .iter()
            .take(CAP)
            .map(|(_, p)| format!("{}\n", p.display()))
            .collect();
        if total > CAP {
            text.push_str(&format!(
                "(Results are truncated: showing {CAP} of {total} matches.)"
            ));
        }
        output(text, None)
    }
}
