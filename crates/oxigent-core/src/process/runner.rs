//! The process runner (C001-T-049, C001-ADR-003): one process per command, in its own process
//! group (Linux, macOS) or Job Object with kill-on-close (Windows), through `process-wrap`.
//!
//! - **Start** (C001-REQ-0502): standard input is an empty pipe, closed at once; the environment
//!   is the one given (the session overlay of C001-T-034 and C001-IF-001 §11); the process is
//!   killed with its tree if the run is dropped.
//! - **Stop** (C001-REQ-0518; C001-IF-012 §9): on a timeout or a cancellation, Linux and macOS send
//!   SIGTERM and SIGCONT to the group, wait the 500 ms grace, then SIGKILL, and probe the group
//!   until it has no member; Windows terminates the job and waits until it holds no process. The
//!   run returns only once the tree is empty.
//!
//! Output is collected whole here; the Bash tool bounds it (C001-T-051).

use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use process_wrap::tokio::{ChildWrapper, CommandWrap, KillOnDrop};
use tokio::io::AsyncReadExt;
use tokio_util::sync::CancellationToken;

/// `CREATE_NO_WINDOW` of the Win32 process-creation flags: the process starts with no console
/// (C001-ADR-013 rules 1 and 3; no other creation flag is set, rule 4).
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// One command to run.
#[derive(Debug, Clone)]
pub struct RunCommand {
    /// The executable.
    pub program: PathBuf,
    /// Its arguments.
    pub args: Vec<OsString>,
    /// The working directory.
    pub cwd: PathBuf,
    /// The whole environment of the process; `None` inherits the host's.
    pub env: Option<Vec<(OsString, OsString)>>,
    /// Text appended after `args` as is: on Windows without quoting (`CommandExt::raw_arg`), for a
    /// `cmd` command line that quotes itself; elsewhere as one more argument. `None` for every
    /// release start; the OS-version lookup seam of the tests sets it (C001-TS-1138).
    pub raw_arg: Option<OsString>,
}

/// Why a run was stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    /// The timeout elapsed.
    Timeout,
    /// The turn was interrupted or the query cancelled.
    Cancelled,
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// The process exited by itself.
    Exited(ExitStatus),
    /// The runtime stopped the process tree.
    Stopped(StopReason),
}

/// The outcome of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    /// Standard output.
    pub stdout: Vec<u8>,
    /// Standard error.
    pub stderr: Vec<u8>,
    /// How it ended.
    pub ended: Ended,
}

/// Runs `command` until it exits, `timeout` elapses or `cancel` fires; in the last two cases the
/// whole process tree is stopped before this returns.
///
/// # Errors
///
/// The I/O error of a process that could not start.
pub async fn run(
    command: &RunCommand,
    timeout: Option<Duration>,
    cancel: &CancellationToken,
) -> io::Result<Finished> {
    let mut inner = tokio::process::Command::new(&command.program);
    inner.args(&command.args);
    if let Some(raw) = &command.raw_arg {
        #[cfg(windows)]
        inner.raw_arg(raw);
        #[cfg(not(windows))]
        inner.arg(raw);
    }
    inner
        .current_dir(&command.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(env) = &command.env {
        inner.env_clear().envs(env.iter().map(|(k, v)| (k, v)));
    }
    let mut wrap = CommandWrap::from(inner);
    #[cfg(unix)]
    wrap.wrap(process_wrap::tokio::ProcessGroup::leader());
    #[cfg(windows)]
    {
        // C001-ADR-013: every start runs off the runtime's console (C001-IF-012 §9 "Console on
        // Windows"; D-057). The flag goes through the wrapper, because `JobObject::pre_spawn`
        // replaces the creation flags set on the inner command.
        wrap.wrap(process_wrap::tokio::CreationFlags(CREATE_NO_WINDOW));
        wrap.wrap(process_wrap::tokio::JobObject);
    }
    wrap.wrap(KillOnDrop);
    let mut child = wrap.spawn()?;
    // C001-REQ-0502: an empty standard input, closed at once.
    drop(child.stdin().take());
    let stdout = child.stdout().take().map(read_all);
    let stderr = child.stderr().take().map(read_all);
    let group = child.id();

    let reason = {
        let wait = child.wait();
        let elapsed = async {
            match timeout {
                Some(t) => tokio::time::sleep(t).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            status = wait => Err(status?),
            () = elapsed => Ok(StopReason::Timeout),
            () = cancel.cancelled() => Ok(StopReason::Cancelled),
        }
    };
    let ended = match reason {
        Err(status) => Ended::Exited(status),
        Ok(reason) => {
            stop(child.as_mut(), group).await;
            Ended::Stopped(reason)
        }
    };
    Ok(Finished {
        stdout: collect(stdout).await,
        stderr: collect(stderr).await,
        ended,
    })
}

/// Stops the tree of `child` and returns once it is empty.
async fn stop(child: &mut dyn ChildWrapper, group: Option<u32>) {
    #[cfg(unix)]
    {
        if let Some(pgid) = group {
            super::unix::request_end(pgid);
            if tokio::time::timeout(super::unix::GRACE, child.wait())
                .await
                .is_err()
            {
                super::unix::force_end(pgid);
                let _ = child.wait().await;
            }
            super::unix::force_until_empty(pgid).await;
        } else {
            let _ = child.start_kill();
            let _ = child.wait().await;
        }
    }
    #[cfg(windows)]
    {
        let _ = group;
        // Terminating the job ends every process in it; the wait returns once it is empty.
        let _ = child.start_kill();
        let _ = child.wait().await;
    }
}

fn read_all<R>(mut reader: R) -> tokio::task::JoinHandle<Vec<u8>>
where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    tokio::spawn(async move {
        let mut out = Vec::new();
        let _ = reader.read_to_end(&mut out).await;
        out
    })
}

async fn collect(handle: Option<tokio::task::JoinHandle<Vec<u8>>>) -> Vec<u8> {
    match handle {
        Some(h) => h.await.unwrap_or_default(),
        None => Vec::new(),
    }
}
