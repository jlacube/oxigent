//! The key helper (C001-T-050; C001-REQ-0207 to C001-REQ-0210).
//!
//! The helper command runs in the shell of the Bash tool (C001-T-048) through the process runner
//! (C001-T-049), with the environment the Bash tool gives its commands (C001-IF-001 §11). Its
//! standard output, trimmed, is the API key: a [`Secret`] that no error text or diagnostic
//! repeats. A run that exits with a non-zero status or prints nothing fails; [`KeyHelper::obtain`]
//! tries [`ATTEMPTS`] times before a turn's first request. A run that takes longer than [`SLOW`]
//! emits warning `auth.key_helper_slow` naming the helper by its credential source
//! (`option:key_helper` or `settings:apiKeyHelper`), never by its command (D-009).

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use oxigent_protocol::{DiagnosticCode, DiagnosticLevel};
use tokio_util::sync::CancellationToken;

use crate::diagnostics::Diagnostics;
use crate::process::runner::{Ended, RunCommand, run};
use crate::process::shell::SessionShell;
use crate::secret::Secret;

/// Consecutive attempts before a turn's first request (C001-REQ-0210).
pub const ATTEMPTS: u32 = 3;

/// Reruns of the helper for one request answered with HTTP 401 or 403 (C001-REQ-0208).
pub const REFRESHES: u32 = 2;

/// A run longer than this is reported (C001-REQ-0209).
pub const SLOW: Duration = Duration::from_secs(10);

/// Why one helper run gave no key; the texts never hold the helper's output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelperFailure {
    /// No shell to run it (C001-REQ-0523).
    NoShell(String),
    /// The process did not start.
    Start(String),
    /// It exited with a non-zero status (`None`: ended by a signal).
    Status(Option<i32>),
    /// It printed nothing but whitespace.
    Empty,
    /// The run was cancelled.
    Cancelled,
}

impl std::fmt::Display for HelperFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoShell(text) => write!(f, "{text}"),
            Self::Start(error) => write!(f, "it did not start: {error}"),
            Self::Status(Some(code)) => write!(f, "it exited with status {code}"),
            Self::Status(None) => write!(f, "it was ended by a signal"),
            Self::Empty => write!(f, "it printed no key"),
            Self::Cancelled => write!(f, "it was cancelled"),
        }
    }
}

/// A key helper of one session.
#[derive(Debug)]
pub struct KeyHelper {
    command: String,
    source: String,
    shell: Arc<SessionShell>,
    env: Option<Vec<(OsString, OsString)>>,
    cwd: PathBuf,
    diagnostics: Diagnostics,
    runs: AtomicU32,
}

impl KeyHelper {
    /// The helper `command` of credential source `source` (its init-message name), run with
    /// `shell` in `cwd` with the environment `env` (`None`: the host's).
    #[must_use]
    pub fn new(
        command: impl Into<String>,
        source: impl Into<String>,
        shell: Arc<SessionShell>,
        env: Option<Vec<(OsString, OsString)>>,
        cwd: PathBuf,
        diagnostics: Diagnostics,
    ) -> Self {
        Self {
            command: command.into(),
            source: source.into(),
            shell,
            env,
            cwd,
            diagnostics,
            runs: AtomicU32::new(0),
        }
    }

    /// How many times the helper has run.
    #[must_use]
    pub fn runs(&self) -> u32 {
        self.runs.load(Ordering::SeqCst)
    }

    /// Runs the helper once.
    ///
    /// # Errors
    ///
    /// [`HelperFailure`] when it gives no key.
    pub async fn run_once(&self, cancel: &CancellationToken) -> Result<Secret, HelperFailure> {
        let shell = self
            .shell
            .get()
            .map_err(|missing| HelperFailure::NoShell(missing.text()))?;
        let command = RunCommand {
            program: shell.path.clone(),
            args: vec!["-c".into(), self.command.clone().into()],
            cwd: self.cwd.clone(),
            env: self.env.clone(),
            raw_arg: None,
        };
        self.runs.fetch_add(1, Ordering::SeqCst);
        let running = run(&command, None, cancel);
        tokio::pin!(running);
        let finished = tokio::select! {
            finished = &mut running => finished,
            () = tokio::time::sleep(SLOW) => {
                self.diagnostics.emit(
                    DiagnosticLevel::Warning,
                    Some(DiagnosticCode::AuthKeyHelperSlow),
                    format!("key helper {} took longer than 10 s", self.source),
                );
                running.await
            }
        }
        .map_err(|e| HelperFailure::Start(e.kind().to_string()))?;
        match finished.ended {
            Ended::Stopped(_) => Err(HelperFailure::Cancelled),
            Ended::Exited(status) if !status.success() => Err(HelperFailure::Status(status.code())),
            Ended::Exited(_) => {
                let key = String::from_utf8_lossy(&finished.stdout).trim().to_owned();
                if key.is_empty() {
                    Err(HelperFailure::Empty)
                } else {
                    let key = Secret::from(key);
                    // The session's scrubber learns the key as soon as it is known (C001-T-018,
                    // C001-NFR-003): the list was built before the helper ran.
                    self.diagnostics.add_secret(key.clone());
                    Ok(key)
                }
            }
        }
    }

    /// Runs the helper up to [`ATTEMPTS`] times until it gives a key (C001-REQ-0210).
    ///
    /// # Errors
    ///
    /// The text of the turn's errors list: the source and the last failure, never the output.
    pub async fn obtain(&self, cancel: &CancellationToken) -> Result<Secret, String> {
        let mut last = HelperFailure::Empty;
        for _ in 0..ATTEMPTS {
            match self.run_once(cancel).await {
                Ok(key) => return Ok(key),
                // A stopped run is no failed attempt: no further attempt follows, and the text
                // names the interrupt, never a helper failure (C001-REQ-0243; C001-T-145).
                Err(HelperFailure::Cancelled) => {
                    return Err(format!(
                        "the turn was interrupted while the key helper ({}) ran",
                        self.source
                    ));
                }
                Err(failure) => last = failure,
            }
        }
        Err(format!(
            "the key helper ({}) failed on {ATTEMPTS} consecutive attempts: {last}",
            self.source
        ))
    }
}
