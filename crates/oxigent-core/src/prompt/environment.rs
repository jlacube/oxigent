//! The environment block that ends the preset prompt (C001-REQ-1106): the working directory, the
//! platform, the operating-system version and the shell of the Bash tool, or the statement that no
//! shell is available. It is built once per session, so the cached prefix stays stable
//! (C001-REQ-1105). No git status snapshot is added in CHG-001 (C001-REQ-1106 parity note).

use std::path::PathBuf;
use std::process::{Command, Stdio};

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
#[must_use]
pub fn os_version() -> String {
    let reported = if cfg!(target_os = "linux") {
        std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .ok()
            .map(|r| format!("Linux {}", r.trim()))
    } else if cfg!(target_os = "macos") {
        output("sw_vers", &["-productVersion"]).map(|v| format!("macOS {v}"))
    } else if cfg!(windows) {
        output("cmd", &["/C", "ver"])
    } else {
        None
    };
    reported
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

/// The trimmed standard output of a short command, `None` when it fails.
fn output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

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
