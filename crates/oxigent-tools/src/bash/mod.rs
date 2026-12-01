//! The Bash tool (C001-COMP-012; C001-T-051; C001-IF-012 §9, C001-IF-013).
//!
//! One new shell process per command (C001-REQ-0501), through the process runner of C001-T-049
//! in the shell of C001-T-048: `<shell> -c 'eval "$1"' oxigent <command>`. The result text is
//! standard output, then `[stderr]` and standard error when there is any, then
//! `[exit code <n>]` for a non-zero exit. A non-zero exit is an error result of kind
//! `command_failed`, except exit 1 of a listed command (C001-REQ-0506), decided on the first
//! subcommand of the command model after assignments and wrappers (C001-IF-011 §4.3). Timeouts:
//! 120 000 ms by default, requests capped at 600 000 ms; on expiry the tree is stopped and the
//! error result of kind `timeout` holds the output so far (C001-REQ-0503 to C001-REQ-0505).
//! Output above the size limit is spilled ([`output`]). The start-up files, the directory
//! carry-over and the environment overlay come with C001-T-052 and C001-T-053.

pub mod output;

use std::ffi::OsString;
use std::sync::Arc;
use std::time::Duration;

use oxigent_core::permission::bash::analyse;
use oxigent_core::permission::bash::model::{Analysis, Purpose};
use oxigent_core::process::runner::{Ended, RunCommand, StopReason, run};
use oxigent_core::process::shell::SessionShell;
use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::seam::BoxFuture;
use oxigent_protocol::{ToolErrorKind, ToolResultContent};
use serde_json::{Value, json};

/// The timeout of a call that requests none, in milliseconds.
pub const DEFAULT_TIMEOUT_MS: u64 = 120_000;

/// The largest timeout a call can request, in milliseconds.
pub const MAX_TIMEOUT_MS: u64 = 600_000;

/// Commands whose exit status 1 is a valid result (C001-REQ-0506).
const EXIT_1_OK: [&str; 8] = ["grep", "rg", "egrep", "fgrep", "find", "diff", "test", "["];

/// The tool's description for the model.
pub const DESCRIPTION: &str = "Runs a shell command in a new bash process and returns its \
standard output, standard error and exit code. Each call starts a fresh shell; the working \
directory carries over between calls. Use `timeout` (milliseconds, at most 600000) for long \
commands; the default is 120000. Large output is shortened, with the full text saved to a file \
whose path the result names.";

/// The tool's input schema (C001-IF-013).
#[must_use]
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "required": ["command"],
        "properties": {
            "command": {"type": "string", "minLength": 1},
            "timeout": {"type": "integer", "minimum": 1},
            "description": {"type": "string"}
        },
        "additionalProperties": false
    })
}

/// The Bash tool of one session.
#[derive(Debug, Clone)]
pub struct BashTool {
    shell: Arc<SessionShell>,
    env: Option<Vec<(OsString, OsString)>>,
}

impl BashTool {
    /// The tool, running commands with `shell`.
    #[must_use]
    pub fn new(shell: Arc<SessionShell>) -> Self {
        Self { shell, env: None }
    }

    /// The tool, giving each command exactly `env` (the per-command environment of C001-IF-001
    /// §11, built afresh for each command, so no change persists, C001-REQ-0514).
    #[must_use]
    pub fn with_env(mut self, env: Vec<(OsString, OsString)>) -> Self {
        self.env = Some(env);
        self
    }
}

impl ToolHandler for BashTool {
    fn name(&self) -> &str {
        "Bash"
    }

    fn read_only(&self) -> bool {
        false
    }

    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let shell = Arc::clone(&self.shell);
        let env = self.env.clone();
        Box::pin(async move { Ok(run_call(&shell, env, &input, &ctx).await) })
    }
}

fn text_output(text: String, error_kind: Option<ToolErrorKind>) -> CallOutput {
    CallOutput {
        content: vec![ToolResultContent::Text { text }],
        is_error: error_kind.is_some(),
        error_kind,
    }
}

async fn run_call(
    shell: &SessionShell,
    env: Option<Vec<(OsString, OsString)>>,
    input: &Value,
    ctx: &CallContext,
) -> CallOutput {
    let command = input["command"].as_str().unwrap_or_default();
    let timeout_ms = input["timeout"]
        .as_u64()
        .map_or(DEFAULT_TIMEOUT_MS, |t| t.min(MAX_TIMEOUT_MS));
    let shell = match shell.get() {
        Ok(shell) => shell,
        Err(missing) => return text_output(missing.text(), Some(ToolErrorKind::ShellNotFound)),
    };
    let spec = RunCommand {
        program: shell.path.clone(),
        args: vec![
            "-c".into(),
            r#"eval "$1""#.into(),
            "oxigent".into(),
            command.into(),
        ],
        cwd: ctx.cwd.clone(),
        env,
    };
    let finished = match run(&spec, Some(Duration::from_millis(timeout_ms)), &ctx.cancel).await {
        Ok(finished) => finished,
        Err(e) => {
            return text_output(
                format!("The command could not start: {e}"),
                Some(ToolErrorKind::CommandFailed),
            );
        }
    };
    let stdout = String::from_utf8_lossy(&finished.stdout);
    let stderr = String::from_utf8_lossy(&finished.stderr);
    let mut text = stdout.into_owned();
    if !stderr.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str("[stderr]\n");
        text.push_str(&stderr);
    }
    let spill = output::spill_path(&ctx.tool_use_id);
    match finished.ended {
        Ended::Stopped(StopReason::Timeout) => {
            let text = format!("Command timed out after {timeout_ms} ms.\n{text}");
            text_output(
                output::bounded(&text, output::FAILURE_LIMIT, &spill),
                Some(ToolErrorKind::Timeout),
            )
        }
        Ended::Stopped(StopReason::Cancelled) => text_output(
            oxigent_core::tools::dispatch::INTERRUPTED_TEXT.to_owned(),
            Some(ToolErrorKind::Interrupted),
        ),
        Ended::Exited(status) => {
            let code = status.code().unwrap_or(-1);
            let failed = code != 0 && !(code == 1 && exit_1_is_valid(command));
            if code != 0 {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&format!("[exit code {code}]"));
            }
            let limit = if failed {
                output::FAILURE_LIMIT
            } else {
                output::SUCCESS_LIMIT
            };
            text_output(
                output::bounded(&text, limit, &spill),
                failed.then_some(ToolErrorKind::CommandFailed),
            )
        }
    }
}

/// Whether exit status 1 of `command` is a valid result: its first subcommand, after
/// assignments and wrappers, is a listed command (C001-REQ-0506).
#[must_use]
pub fn exit_1_is_valid(command: &str) -> bool {
    let Analysis::Parsed(subcommands) = analyse(command) else {
        return false;
    };
    let Some(words) = subcommands
        .first()
        .and_then(|first| first.stripped(Purpose::Restriction))
    else {
        return false;
    };
    match words.first().map(|w| w.text.as_str()) {
        Some("git") => matches!(words.get(1).map(|w| w.text.as_str()), Some("diff" | "grep")),
        Some(name) => EXIT_1_OK.contains(&name),
        None => false,
    }
}
