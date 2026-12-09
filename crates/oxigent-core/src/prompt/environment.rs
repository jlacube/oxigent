//! The environment block that ends the preset prompt (C001-REQ-1106): the working directory, the
//! platform, the operating-system version and the shell of the Bash tool, or the statement that no
//! shell is available. It is built once per session, so the cached prefix stays stable
//! (C001-REQ-1105). No git status snapshot is added in CHG-001 (C001-REQ-1106 parity note).

use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::OnceCell;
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
    /// The facts of this host for the working directory `cwd`, the shell `shell` and the
    /// operating-system version `os_version` (from [`os_version`], read before the block is built).
    #[must_use]
    pub fn detect(cwd: String, shell: Option<PathBuf>, os_version: String) -> Self {
        Self {
            cwd,
            platform: std::env::consts::OS.to_owned(),
            os_version,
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

/// The process's OS-version lookup result: set by the first [`os_version`] call (C001-REQ-1113).
static VERSION: OnceCell<String> = OnceCell::const_new();

/// The operating-system version the host reports: the kernel release on Linux, the product
/// version of `sw_vers` on macOS, the output of `ver` on Windows; `unknown` when it cannot be
/// read. The lookup runs on the caller's Tokio runtime (C001-CON-15), and every later call reuses
/// the first completed lookup's result. A lookup whose future is dropped (an interrupt, a cancel
/// or a drop of the session start) is not kept: its process is stopped with the future, the cell
/// stays empty, and the next call runs the lookup again (C001-REQ-1115).
pub async fn os_version() -> String {
    VERSION
        .get_or_init(|| async { read_os_version(&Lookup::current()).await })
        .await
        .clone()
}

/// The release lookup: its command (`None` on Linux, where a file is read), its time limit and the
/// Linux version file (C001-IF-012 §9 "Console on Windows", item 7).
#[derive(Debug, Clone)]
struct Lookup {
    command: Option<RunCommand>,
    limit: Duration,
    linux_file: PathBuf,
}

/// The longest a version command may run before the runner stops it.
const VERSION_LIMIT: Duration = Duration::from_secs(10);

impl Lookup {
    fn release() -> Self {
        Self {
            command: version_command(),
            limit: VERSION_LIMIT,
            linux_file: PathBuf::from("/proc/sys/kernel/osrelease"),
        }
    }

    /// The release lookup with the test seam's replacements, where the `lookup-seam` feature is on.
    fn current() -> Self {
        #[cfg(feature = "lookup-seam")]
        return seam::apply(Self::release());
        #[cfg(not(feature = "lookup-seam"))]
        Self::release()
    }
}

/// The version the lookup reads, with its platform prefix; `unknown` when the file or the output
/// is missing, fails, or holds only white space (C001-REQ-1114): the blank check comes before the
/// prefix, so a blank answer never becomes `Linux ` or `macOS `.
async fn read_os_version(lookup: &Lookup) -> String {
    let raw = if cfg!(target_os = "linux") {
        std::fs::read_to_string(&lookup.linux_file).ok()
    } else {
        match &lookup.command {
            Some(command) => output(command, lookup.limit).await,
            None => None,
        }
    };
    let Some(version) = raw.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()) else {
        return "unknown".to_owned();
    };
    if cfg!(target_os = "linux") {
        format!("Linux {version}")
    } else if cfg!(target_os = "macos") {
        format!("macOS {version}")
    } else {
        version
    }
}

/// The command that reports the version on this platform: `sw_vers -productVersion` on macOS,
/// `cmd /D /C ver` on Windows (`/D`: no AutoRun command runs first); `None` where a file is read
/// instead (Linux) or no command is known (C001-IF-012 §9 item 7).
fn version_command() -> Option<RunCommand> {
    let (program, args): (&str, &[&str]) = if cfg!(target_os = "macos") {
        ("sw_vers", &["-productVersion"])
    } else if cfg!(windows) {
        ("cmd", &["/D", "/C", "ver"])
    } else {
        return None;
    };
    Some(RunCommand {
        program: program.into(),
        args: args.iter().map(OsString::from).collect(),
        cwd: std::env::temp_dir(),
        env: None,
        raw_arg: None,
    })
}

/// The trimmed standard output of `command`, `None` when it fails. The command goes through the
/// process runner of C001-COMP-016 like every other start of the runtime (D-066, C001-REQ-1113):
/// off the console on Windows (C001-ADR-013), in its own job or process group, stopped with its
/// tree when dropped or after `limit`.
async fn output(command: &RunCommand, limit: Duration) -> Option<String> {
    let finished = run(command, Some(limit), &CancellationToken::new())
        .await
        .ok()?;
    match finished.ended {
        Ended::Exited(status) if status.success() => {
            Some(String::from_utf8_lossy(&finished.stdout).trim().to_owned())
        }
        _ => None,
    }
}

/// The lookup seam of the CAP-11 test setup (C001-AC-1113.1, C001-AC-1114.1): in test builds only
/// (the non-default `lookup-seam` feature, enabled from `oxigent-it`'s dev-dependencies), a test
/// process replaces the lookup's program, arguments, time limit or Linux version file before its
/// first environment block. The replaced lookup still goes through the runner.
#[cfg(feature = "lookup-seam")]
pub mod seam {
    use std::ffi::OsString;
    use std::path::PathBuf;
    use std::sync::{Mutex, PoisonError};
    use std::time::Duration;

    use super::{Lookup, RunCommand, VERSION};

    /// Replacements of the lookup; a value left `None` keeps its release value.
    #[derive(Debug, Clone, Default)]
    pub struct LookupSeam {
        /// The program to start in place of `cmd` or `sw_vers`.
        pub program: Option<PathBuf>,
        /// Its arguments in place of the release arguments.
        pub args: Option<Vec<OsString>>,
        /// Text appended after the arguments as is (on Windows without quoting), for a `cmd`
        /// command line that quotes itself (C001-TS-1138).
        pub raw_command_line: Option<OsString>,
        /// The time limit in place of 10 s.
        pub limit: Option<Duration>,
        /// The Linux version file in place of `/proc/sys/kernel/osrelease`.
        pub linux_version_file: Option<PathBuf>,
    }

    /// The seam was set after the process's lookup had run, so it could not take effect.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LookupAlreadyRan;

    impl std::fmt::Display for LookupAlreadyRan {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("the OS-version lookup of this process has already run")
        }
    }

    impl std::error::Error for LookupAlreadyRan {}

    static SEAM: Mutex<Option<LookupSeam>> = Mutex::new(None);

    /// Sets the replacements for this process's lookup.
    ///
    /// # Errors
    ///
    /// [`LookupAlreadyRan`] once the lookup has run, so a test cannot pass on a stale value.
    pub fn set(seam: LookupSeam) -> Result<(), LookupAlreadyRan> {
        if VERSION.initialized() {
            return Err(LookupAlreadyRan);
        }
        *SEAM.lock().unwrap_or_else(PoisonError::into_inner) = Some(seam);
        Ok(())
    }

    pub(super) fn apply(mut lookup: Lookup) -> Lookup {
        let Some(seam) = SEAM.lock().unwrap_or_else(PoisonError::into_inner).clone() else {
            return lookup;
        };
        if seam.program.is_some() || seam.args.is_some() || seam.raw_command_line.is_some() {
            let base = lookup.command.take().unwrap_or_else(|| RunCommand {
                program: PathBuf::new(),
                args: Vec::new(),
                cwd: std::env::temp_dir(),
                env: None,
                raw_arg: None,
            });
            lookup.command = Some(RunCommand {
                program: seam.program.unwrap_or(base.program),
                args: seam.args.unwrap_or(base.args),
                raw_arg: seam.raw_command_line.or(base.raw_arg),
                ..base
            });
        }
        if let Some(limit) = seam.limit {
            lookup.limit = limit;
        }
        if let Some(file) = seam.linux_version_file {
            lookup.linux_file = file;
        }
        lookup
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D-066 (C001-DOD-032, C001-CON-15): the version lookup starts its process only through the
    /// process runner, on the caller's runtime. The module holds no direct process start and
    /// creates no runtime of its own, and the platform's command is a runner command.
    #[test]
    fn the_version_lookup_goes_through_the_process_runner_d066() {
        let source = include_str!("environment.rs");
        let forbidden = [
            "std::process::Command",
            "process::Command::new",
            "Command::new(",
            "runtime::Builder",
            "Runtime::new",
            "block_on(",
            "thread::spawn",
            "thread::scope",
        ];
        let test_start = source.find("#[cfg(test)]").unwrap_or(source.len());
        for pattern in forbidden {
            assert!(
                !source[..test_start].contains(pattern),
                "{pattern} outside the tests: a start outside the runner or a runtime of its own"
            );
        }
        let command = version_command();
        if cfg!(windows) {
            let command = command.expect("a command on Windows");
            assert_eq!(command.program, PathBuf::from("cmd"));
            assert_eq!(command.args, ["/D", "/C", "ver"]);
            assert_eq!(command.raw_arg, None);
        } else if cfg!(target_os = "macos") {
            let command = command.expect("a command on macOS");
            assert_eq!(command.program, PathBuf::from("sw_vers"));
            assert_eq!(command.args, ["-productVersion"]);
        } else {
            assert!(command.is_none(), "Linux reads /proc, no process");
        }
    }

    /// The lookup runs on the caller's runtime, a current-thread one included (C001-CON-15): it
    /// gives the host's version through the runner, and the second call returns the first result.
    #[tokio::test(flavor = "current_thread")]
    async fn the_version_is_read_on_the_callers_current_thread_runtime() {
        let first = os_version().await;
        assert_ne!(first, "unknown", "the runner gave no version");
        assert_eq!(os_version().await, first);
        // A fresh read, past the process cache, gives the same version.
        assert_eq!(read_os_version(&Lookup::release()).await, first);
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
