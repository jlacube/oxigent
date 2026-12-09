//! The environment block that ends the preset prompt (C001-REQ-1106): the working directory, the
//! platform, the operating-system version and the shell of the Bash tool, or the statement that no
//! shell is available. It is built once per session, so the cached prefix stays stable
//! (C001-REQ-1105). No git status snapshot is added in CHG-001 (C001-REQ-1106 parity note).

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use tokio_util::sync::CancellationToken;

use crate::process::runner::{Ended, RunCommand, run};

/// The facts the environment block states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
    /// The working directory, as the session runs in it.
    pub cwd: String,
    /// `linux`, `macos` or `windows` ([`std::env::consts::OS`]).
    pub platform: String,
    /// The operating-system version the host reports.
    pub os_version: String,
    /// The shell the Bash tool runs commands with; `None` when none is found.
    pub shell: Option<PathBuf>,
}

/// The text of the shell line when the runtime finds no shell for the Bash tool.
pub const NO_SHELL: &str = "none available: the Bash tool cannot run commands on this host";

impl Environment {
    /// The facts of this host for the working directory `cwd` and the shell `shell`.
    #[must_use]
    pub fn detect(cwd: String, shell: Option<PathBuf>) -> Self {
        Self {
            cwd,
            platform: std::env::consts::OS.to_owned(),
            os_version: os_version(),
            shell,
        }
    }

    /// The block, without a trailing newline.
    #[must_use]
    pub fn block(&self) -> String {
        let shell = self
            .shell
            .as_ref()
            .map_or_else(|| NO_SHELL.to_owned(), |s| s.display().to_string());
        format!(
            "<environment>\nWorking directory: {}\nPlatform: {}\nOS version: {}\nShell: {}\n</environment>",
            self.cwd, self.platform, self.os_version, shell
        )
    }
}

/// The operating-system version the host reports: the kernel release on Linux, the product
/// version of `sw_vers` on macOS, the output of `ver` on Windows; `unknown` when it cannot be read.
/// Read once per process: the version cannot change while the process runs.
#[must_use]
pub fn os_version() -> String {
    static VERSION: OnceLock<String> = OnceLock::new();
    VERSION.get_or_init(read_os_version).clone()
}

fn read_os_version() -> String {
    let reported = if cfg!(target_os = "linux") {
        std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .ok()
            .map(|r| format!("Linux {}", r.trim()))
    } else {
        version_command()
            .and_then(|command| output(&command))
            .map(|v| {
                if cfg!(target_os = "macos") {
                    format!("macOS {v}")
                } else {
                    v
                }
            })
    };
    reported
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

/// The longest a version command may run before the runner stops it.
const VERSION_LIMIT: Duration = Duration::from_secs(10);

/// The command that reports the version on this platform: `sw_vers -productVersion` on macOS,
/// `cmd /C ver` on Windows; `None` where a file is read instead (Linux) or no command is known.
fn version_command() -> Option<RunCommand> {
    let (program, args): (&str, &[&str]) = if cfg!(target_os = "macos") {
        ("sw_vers", &["-productVersion"])
    } else if cfg!(windows) {
        ("cmd", &["/C", "ver"])
    } else {
        return None;
    };
    Some(RunCommand {
        program: program.into(),
        args: args.iter().map(OsString::from).collect(),
        cwd: std::env::temp_dir(),
        env: None,
    })
}

/// The trimmed standard output of `command`, `None` when it fails. The command goes through the
/// process runner of C001-COMP-016 like every other start of the runtime (D-066, 10-spec Round
/// 57): off the console on Windows (C001-ADR-013), in its own job or process group, stopped when
/// dropped or after [`VERSION_LIMIT`]. The runner is asynchronous and the environment block is
/// built from synchronous code, inside or outside a Tokio runtime, so the run gets a thread and a
/// current-thread runtime of its own.
fn output(command: &RunCommand) -> Option<String> {
    let finished = std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .ok()?;
                runtime
                    .block_on(run(command, Some(VERSION_LIMIT), &CancellationToken::new()))
                    .ok()
            })
            .join()
            .ok()
            .flatten()
    })?;
    match finished.ended {
        Ended::Exited(status) if status.success() => {
            Some(String::from_utf8_lossy(&finished.stdout).trim().to_owned())
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D-066 (C001-DOD-032): the version lookup starts its process only through the process
    /// runner. The module holds no direct process start, and the platform's command is a runner
    /// command.
    #[test]
    fn the_version_lookup_goes_through_the_process_runner_d066() {
        let source = include_str!("environment.rs");
        let direct = [
            "std::process::Command",
            "process::Command::new",
            "Command::new(",
        ];
        let test_start = source.find("#[cfg(test)]").unwrap_or(source.len());
        for pattern in direct {
            assert!(
                !source[..test_start].contains(pattern),
                "a direct process start ({pattern}) outside the runner"
            );
        }
        let command = version_command();
        if cfg!(windows) {
            let command = command.expect("a command on Windows");
            assert_eq!(command.program, PathBuf::from("cmd"));
            assert_eq!(command.args, ["/C", "ver"]);
        } else if cfg!(target_os = "macos") {
            let command = command.expect("a command on macOS");
            assert_eq!(command.program, PathBuf::from("sw_vers"));
            assert_eq!(command.args, ["-productVersion"]);
        } else {
            assert!(command.is_none(), "Linux reads /proc, no process");
        }
    }

    /// The lookup through the runner gives the host's version, from synchronous code and from
    /// inside a Tokio runtime alike, and the same value each time.
    #[test]
    fn the_version_is_read_inside_and_outside_a_runtime() {
        let outside = os_version();
        assert_ne!(outside, "unknown", "the runner gave no version");
        let inside = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async { os_version() });
        assert_eq!(inside, outside);
        // A fresh read inside a runtime also succeeds (the cache is not what answers).
        let fresh = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async { read_os_version() });
        assert_eq!(fresh, outside);
    }

    #[test]
    fn the_block_states_each_fact() {
        let env = Environment {
            cwd: "/home/ci/my project/Zoë".to_owned(),
            platform: "linux".to_owned(),
            os_version: "Linux 6.8.0".to_owned(),
            shell: Some(PathBuf::from("/bin/bash")),
        };
        assert_eq!(
            env.block(),
            "<environment>\nWorking directory: /home/ci/my project/Zoë\nPlatform: linux\n\
             OS version: Linux 6.8.0\nShell: /bin/bash\n</environment>"
        );
        let none = Environment { shell: None, ..env };
        assert!(none.block().contains(NO_SHELL));
    }
}
