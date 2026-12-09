//! The Bash tool (C001-COMP-012; C001-T-051, C001-T-052, C001-T-053; C001-IF-012 §9,
//! C001-IF-013).
//!
//! One new shell process per command (C001-REQ-0501), through the process runner of C001-T-049
//! in the shell of C001-T-048: `<shell> -c '<prelude>; eval "$1"; <epilogue>' oxigent <command>`,
//! started in the session's current directory ([`shell_state`]). The prelude sources
//! `~/.bashrc` or `~/.zshrc` when it exists and enables alias expansion (C001-REQ-0508); the
//! epilogue writes the final directory to the command's report file ([`epilogue`]), from which
//! the next start directory is decided (C001-REQ-0510 to C001-REQ-0513, C001-REQ-0527).
//!
//! The result text is standard output, then `[stderr]` and standard error when there is any,
//! then `[exit code <n>]` for a non-zero exit, then the reset notice when there is one. A
//! non-zero exit is an error result of kind `command_failed`, except exit 1 of a listed command
//! (C001-REQ-0506), decided on the first subcommand of the command model after assignments and
//! wrappers (C001-IF-011 §4.3). Timeouts: 120 000 ms by default, requests capped at 600 000 ms;
//! on expiry the tree is stopped and the error result of kind `timeout` holds the output so far
//! (C001-REQ-0503 to C001-REQ-0505). Output above the size limit is spilled ([`output`]).

pub mod epilogue;
pub mod output;
pub mod paths;
pub mod shell_read;
pub mod shell_state;
pub mod start_dir;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use oxigent_core::permission::bash::analyse;
use oxigent_core::permission::bash::model::{Analysis, Purpose};
use oxigent_core::process::runner::{Ended, RunCommand, StopReason, run};
use oxigent_core::process::shell::{SessionShell, ShellKind};
use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::seam::BoxFuture;
use oxigent_protocol::{ToolErrorKind, ToolResultContent};
use serde_json::{Value, json};

use epilogue::ReportFile;
use shell_state::ShellState;

/// The timeout of a call that requests none, in milliseconds.
pub const DEFAULT_TIMEOUT_MS: u64 = 120_000;

/// The largest timeout a call can request, in milliseconds.
pub const MAX_TIMEOUT_MS: u64 = 600_000;

/// Whether `word` is an `env` operand `NAME=value`: a name of letters, digits and underscores
/// not starting with a digit, then `=`.
fn is_name_value(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        name.chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// Commands whose exit status 1 is a valid result (C001-REQ-0506).
const EXIT_1_OK: [&str; 8] = ["grep", "rg", "egrep", "fgrep", "find", "diff", "test", "["];

/// The tool's description for the model, from its versioned file (C001-T-066).
pub fn description() -> &'static str {
    crate::descriptions::text("Bash")
}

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

/// Whether a directory lies inside the session's working directories.
pub type InsideRule = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

/// The Bash tool of one session.
#[derive(Clone)]
pub struct BashTool {
    shell: Arc<SessionShell>,
    env: Option<Vec<(OsString, OsString)>>,
    state: Arc<ShellState>,
    inside: Option<InsideRule>,
    spill: Option<Arc<oxigent_core::store::spill::SpillDir>>,
    read_state: Option<Arc<crate::read_state::ReadState>>,
}

impl std::fmt::Debug for BashTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BashTool")
            .field("shell", &self.shell)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

impl BashTool {
    /// The tool, running commands with `shell`.
    #[must_use]
    pub fn new(shell: Arc<SessionShell>) -> Self {
        Self {
            shell,
            env: None,
            state: Arc::default(),
            inside: None,
            spill: None,
            read_state: None,
        }
    }

    /// The tool, recording a single-file shell read in the session's read state for the Edit tool
    /// (C001-REQ-0431).
    #[must_use]
    pub fn with_read_state(mut self, state: Arc<crate::read_state::ReadState>) -> Self {
        self.read_state = Some(state);
        self
    }

    /// The tool, spilling oversized output into the session's spill directory (C001-T-054);
    /// without one, into the host's temporary directory.
    #[must_use]
    pub fn with_spill(mut self, spill: Option<Arc<oxigent_core::store::spill::SpillDir>>) -> Self {
        self.spill = spill;
        self
    }

    /// The tool, giving each command exactly `env` (the per-command environment of C001-IF-001
    /// §11, built afresh for each command, so no change persists, C001-REQ-0514).
    #[must_use]
    pub fn with_env(mut self, env: Vec<(OsString, OsString)>) -> Self {
        self.env = Some(env);
        self
    }

    /// The tool, deciding "inside the working directories" with `inside` (the permission
    /// engine's working directories, C001-IF-011 §8); without it, inside the primary one.
    #[must_use]
    pub fn with_working_dirs(mut self, inside: InsideRule) -> Self {
        self.inside = Some(inside);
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

    /// The carried-over session directory while it exists; `None` (the primary working
    /// directory) when there is none or the start-directory check would reset it (C001-IF-011 §5
    /// "Directory changes" item 1; defect D-026).
    fn start_dir(&self) -> Option<std::path::PathBuf> {
        self.state.current().filter(|dir| dir.is_dir())
    }

    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let tool = self.clone();
        Box::pin(async move { Ok(tool.run_call(&input, &ctx).await) })
    }
}

fn text_output(text: String, error_kind: Option<ToolErrorKind>) -> CallOutput {
    CallOutput {
        content: vec![ToolResultContent::Text { text }],
        is_error: error_kind.is_some(),
        error_kind,
    }
}

/// The prelude of `kind` (C001-REQ-0508).
fn prelude(kind: ShellKind) -> &'static str {
    match kind {
        ShellKind::Bash => "if [ -f ~/.bashrc ]; then . ~/.bashrc; fi; shopt -s expand_aliases",
        ShellKind::Zsh => "if [ -f ~/.zshrc ]; then . ~/.zshrc; fi; setopt aliases",
    }
}

/// `env` (or the host environment) with the report variable set last (C001-REQ-0529).
fn command_env(env: Option<&[(OsString, OsString)]>, report: &Path) -> Vec<(OsString, OsString)> {
    let mut vars: Vec<(OsString, OsString)> = match env {
        Some(env) => env.to_vec(),
        None => std::env::vars_os().collect(),
    };
    let same = |name: &OsString| {
        let name = name.to_string_lossy();
        if cfg!(windows) {
            name.eq_ignore_ascii_case(epilogue::VARIABLE)
        } else {
            name == epilogue::VARIABLE
        }
    };
    vars.retain(|(k, _)| !same(k));
    vars.push((epilogue::VARIABLE.into(), paths::shell_form(report).into()));
    vars
}

impl BashTool {
    async fn run_call(&self, input: &Value, ctx: &CallContext) -> CallOutput {
        let command = input["command"].as_str().unwrap_or_default();
        let timeout_ms = input["timeout"]
            .as_u64()
            .map_or(DEFAULT_TIMEOUT_MS, |t| t.min(MAX_TIMEOUT_MS));
        let shell = match self.shell.get() {
            Ok(shell) => shell,
            Err(missing) => {
                return text_output(missing.text(), Some(ToolErrorKind::ShellNotFound));
            }
        };
        let primary = ctx.cwd.clone();
        // C001-T-122: the start-directory check before the start.
        let (mut start, mut start_reset) =
            match start_dir::check(&self.state.start_dir(&primary), &primary) {
                Ok(checked) => checked,
                Err(text) => return text_output(text, Some(ToolErrorKind::NotFound)),
            };
        if start_reset {
            self.state.set(start.clone());
        }
        let report = match ReportFile::create() {
            Ok(report) => report,
            Err(e) => {
                return text_output(
                    format!("The command could not start: no directory report file ({e})"),
                    Some(ToolErrorKind::CommandFailed),
                );
            }
        };
        let script = format!(
            "{}; eval \"$1\"; {}",
            prelude(shell.kind),
            epilogue::epilogue()
        );
        let mut spec = RunCommand {
            program: shell.path.clone(),
            args: vec!["-c".into(), script.into(), "oxigent".into(), command.into()],
            cwd: start.clone(),
            env: Some(command_env(self.env.as_deref(), report.path())),
            raw_arg: None,
        };
        let timeout = Some(Duration::from_millis(timeout_ms));
        let mut first = run(&spec, timeout, &ctx.cancel).await;
        // A start that failed because the directory disappeared after the check gets one new
        // start, checked the same way (C001-IF-012 §9).
        if first.is_err() && !start.is_dir() {
            match start_dir::check(&start, &primary) {
                Ok((dir, _)) => {
                    start = dir;
                    start_reset = true;
                    self.state.set(start.clone());
                    spec.cwd = start.clone();
                    first = run(&spec, timeout, &ctx.cancel).await;
                }
                Err(text) => {
                    drop(report);
                    return text_output(text, Some(ToolErrorKind::NotFound));
                }
            }
        }
        let with_notice = |mut text: String, reset: bool| {
            if reset {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&shell_state::notice(&primary));
            }
            text
        };
        let finished = match first {
            Ok(finished) => finished,
            Err(e) => {
                drop(report);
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
        let spill = self.spill.as_ref().and_then(|s| s.dir().ok()).map_or_else(
            || output::spill_path(&ctx.tool_use_id),
            |dir| {
                dir.join(oxigent_core::store::spill::sanitise(&format!(
                    "{}.txt",
                    ctx.tool_use_id
                )))
            },
        );
        match finished.ended {
            // A call the runtime stopped gives no report: the start directory stays.
            Ended::Stopped(StopReason::Timeout) => {
                drop(report);
                let text = format!("Command timed out after {timeout_ms} ms.\n{text}");
                text_output(
                    with_notice(
                        output::bounded(&text, output::FAILURE_LIMIT, &spill),
                        start_reset,
                    ),
                    Some(ToolErrorKind::Timeout),
                )
            }
            Ended::Stopped(StopReason::Cancelled) => {
                drop(report);
                text_output(
                    oxigent_core::tools::dispatch::INTERRUPTED_TEXT.to_owned(),
                    Some(ToolErrorKind::Interrupted),
                )
            }
            Ended::Exited(status) => {
                let code = status.code().unwrap_or(-1);
                // C001-REQ-0431: a single-file shell read that exited with code 0.
                if code == 0
                    && let Some(state) = &self.read_state
                    && let Some(file) = shell_read::file_read(command, &start)
                    && let Ok(bytes) = std::fs::read(&file)
                {
                    state.record(&file, &bytes, false);
                }
                let outcome = report.read();
                drop(report);
                let inside = |dir: &Path| match &self.inside {
                    Some(rule) => rule(dir),
                    None => shell_state::inside_primary(&primary, dir),
                };
                let (next, reset) = shell_state::next(&start, &primary, code, &outcome, &inside);
                self.state.set(next);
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
                // One notice per tool result, also when the start and the report both reset.
                let text = with_notice(output::bounded(&text, limit, &spill), reset || start_reset);
                text_output(text, failed.then_some(ToolErrorKind::CommandFailed))
            }
        }
    }
}

impl BashTool {
    /// The next start directory.
    #[must_use]
    pub fn current_dir(&self, primary: &Path) -> PathBuf {
        self.state.start_dir(primary)
    }
}

/// Whether exit status 1 of `command` is a valid result: its first subcommand, after
/// assignments and wrappers (C001-IF-011 §4.3) and then a leading `env` without options with its
/// `NAME=value` operands (C001-IF-012 §9, Q-envexit-01), is a listed command (C001-REQ-0506).
/// The `env` step belongs to this rule only, never to the permission analysis.
#[must_use]
pub fn exit_1_is_valid(command: &str) -> bool {
    let Analysis::Parsed(subcommands) = analyse(command) else {
        return false;
    };
    let Some(mut words) = subcommands
        .first()
        .and_then(|first| first.stripped(Purpose::Restriction))
    else {
        return false;
    };
    if words.first().is_some_and(|w| w.text == "env")
        && !words.get(1).is_some_and(|w| w.text.starts_with('-'))
    {
        words = &words[1..];
        while words.first().is_some_and(|w| is_name_value(&w.text)) {
            words = &words[1..];
        }
    }
    match words.first().map(|w| w.text.as_str()) {
        Some("git") => matches!(words.get(1).map(|w| w.text.as_str()), Some("diff" | "grep")),
        Some(name) => EXIT_1_OK.contains(&name),
        None => false,
    }
}
