//! Shell location for the Bash tool (C001-T-048; C001-IF-012 §9 "Shell", "Shell not found").
//!
//! - **Linux and macOS** (C001-REQ-0507): `$SHELL` when its file name is `bash` or `zsh` and it
//!   names an existing file, else the first `bash` on `PATH`.
//! - **Windows** (C001-REQ-0519 to C001-REQ-0522): with the `git_bash_path` option, only that path;
//!   without it, `bin\bash.exe` of the Git installation holding the first `git.exe` on `PATH`,
//!   else `%ProgramFiles%\Git\bin\bash.exe`. A candidate under `%SystemRoot%\System32` (the WSL
//!   launcher) or `%LOCALAPPDATA%\Microsoft\WindowsApps` (its app-execution alias) is never used,
//!   compared on its absolute and, when canonicalisation succeeds, its canonical path, without
//!   regard to letter case (the case rule of Windows, C001-IF-011 §6).
//! - **Not found** (C001-REQ-0523): [`ShellNotFound`] names the locations searched; with the
//!   option set, that path alone.
//!
//! The rules read a [`HostEnv`] rather than the process environment, so tests can give their own
//! values; [`SessionShell`] runs the discovery once per session.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The host-process environment variables the rules read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostEnv {
    /// `SHELL`.
    pub shell: Option<OsString>,
    /// `PATH`.
    pub path: Option<OsString>,
    /// `SystemRoot` (Windows).
    pub system_root: Option<OsString>,
    /// `LOCALAPPDATA` (Windows).
    pub local_app_data: Option<OsString>,
    /// `ProgramFiles` (Windows).
    pub program_files: Option<OsString>,
}

impl HostEnv {
    /// The values of the running process.
    #[must_use]
    pub fn from_process() -> Self {
        Self {
            shell: std::env::var_os("SHELL"),
            path: std::env::var_os("PATH"),
            system_root: std::env::var_os("SystemRoot"),
            local_app_data: std::env::var_os("LOCALAPPDATA"),
            program_files: std::env::var_os("ProgramFiles"),
        }
    }
}

/// The kind of a located shell: it decides the start-up file the prelude sources
/// (C001-REQ-0508).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellKind {
    /// bash (Git Bash on Windows).
    Bash,
    /// zsh.
    Zsh,
}

/// A located shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shell {
    /// The executable.
    pub path: PathBuf,
    /// Its kind.
    pub kind: ShellKind,
}

/// No shell was found (ERR-TOOL-001, kind `shell_not_found`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellNotFound {
    /// The locations searched, in order.
    pub searched: Vec<String>,
}

impl ShellNotFound {
    /// The text of the error result (C001-IF-012 §9).
    #[must_use]
    pub fn text(&self) -> String {
        format!(
            "No shell found for the Bash tool. Searched: {}.",
            self.searched.join(", ")
        )
    }

    /// The message of warning `bash.git_bash_missing` (C001-REQ-0524).
    #[must_use]
    pub fn warning(&self) -> String {
        format!(
            "Git Bash was not found, so the Bash tool cannot run commands (searched: {}); install \
             Git for Windows or set the git_bash_path option (OXIGENT_GIT_BASH_PATH for the CLI \
             app)",
            self.searched.join(", ")
        )
    }
}

impl std::fmt::Display for ShellNotFound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text())
    }
}

impl std::error::Error for ShellNotFound {}

/// The shell of this platform: [`locate_windows`] on Windows, [`locate_unix`] elsewhere. The
/// option applies on Windows only.
///
/// # Errors
///
/// [`ShellNotFound`] naming the locations searched.
pub fn locate(git_bash_path: Option<&Path>, env: &HostEnv) -> Result<Shell, ShellNotFound> {
    if cfg!(windows) {
        locate_windows(git_bash_path, env)
    } else {
        locate_unix(env)
    }
}

/// The rule of Linux and macOS (C001-REQ-0507).
///
/// # Errors
///
/// [`ShellNotFound`] naming the `SHELL` value and the `PATH` lookup of `bash`.
pub fn locate_unix(env: &HostEnv) -> Result<Shell, ShellNotFound> {
    if let Some(shell) = env.shell.as_deref().filter(|s| !s.is_empty()) {
        let path = PathBuf::from(shell);
        let kind = match path.file_name().and_then(OsStr::to_str) {
            Some("bash") => Some(ShellKind::Bash),
            Some("zsh") => Some(ShellKind::Zsh),
            _ => None,
        };
        if let Some(kind) = kind
            && is_executable(&path)
        {
            return Ok(Shell { path, kind });
        }
    }
    if let Some(found) = on_path(env.path.as_deref(), "bash") {
        return Ok(Shell {
            path: found,
            kind: ShellKind::Bash,
        });
    }
    let shell = env.shell.as_deref().map_or_else(
        || "(unset)".to_owned(),
        |s| s.to_string_lossy().into_owned(),
    );
    Err(ShellNotFound {
        searched: vec![format!("SHELL={shell}"), "bash on PATH".to_owned()],
    })
}

/// The rule of Windows (C001-REQ-0519 to C001-REQ-0522).
///
/// # Errors
///
/// [`ShellNotFound`] naming the configured path, or the discovery candidates.
pub fn locate_windows(git_bash_path: Option<&Path>, env: &HostEnv) -> Result<Shell, ShellNotFound> {
    let never = never_used(env);
    let usable = |candidate: &Path| candidate.is_file() && !excluded(candidate, &never);
    let bash = |path: PathBuf| Shell {
        path,
        kind: ShellKind::Bash,
    };
    // C001-REQ-0520: the configured path only, without a fallback.
    if let Some(configured) = git_bash_path {
        return if usable(configured) {
            Ok(bash(configured.to_path_buf()))
        } else {
            Err(ShellNotFound {
                searched: vec![configured.display().to_string()],
            })
        };
    }
    let mut searched = Vec::new();
    // C001-REQ-0521: the Git installation of the first git.exe on PATH.
    match on_path(env.path.as_deref(), "git.exe").and_then(|git| git_root(&git)) {
        Some(root) => {
            let candidate = root.join("bin").join("bash.exe");
            if usable(&candidate) {
                return Ok(bash(candidate));
            }
            searched.push(candidate.display().to_string());
        }
        None => searched.push("git.exe on PATH".to_owned()),
    }
    if let Some(program_files) = &env.program_files {
        let candidate = Path::new(program_files)
            .join("Git")
            .join("bin")
            .join("bash.exe");
        if usable(&candidate) {
            return Ok(bash(candidate));
        }
        searched.push(candidate.display().to_string());
    }
    Err(ShellNotFound { searched })
}

/// The Git installation root of a `git.exe`: the parent of the `cmd`, `bin` or `mingw64\bin`
/// directory holding it.
fn git_root(git: &Path) -> Option<PathBuf> {
    let dir = git.parent()?;
    let name = |p: &Path| {
        p.file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
    };
    let parent = dir.parent()?;
    match name(dir).as_deref() {
        Some("bin") if name(parent).as_deref() == Some("mingw64") => {
            parent.parent().map(Path::to_path_buf)
        }
        Some("cmd" | "bin") => Some(parent.to_path_buf()),
        _ => None,
    }
}

/// The directories whose `bash.exe` starts WSL (C001-REQ-0522), in their absolute and canonical
/// forms.
fn never_used(env: &HostEnv) -> Vec<String> {
    let mut dirs = Vec::new();
    if let Some(root) = &env.system_root {
        dirs.push(Path::new(root).join("System32"));
    }
    if let Some(local) = &env.local_app_data {
        dirs.push(Path::new(local).join("Microsoft").join("WindowsApps"));
    }
    dirs.iter().flat_map(|d| forms(d)).collect()
}

/// Whether `candidate` lies under one of `never` in either of its forms.
fn excluded(candidate: &Path, never: &[String]) -> bool {
    forms(candidate).iter().any(|form| {
        never.iter().any(|dir| {
            form.strip_prefix(dir.as_str())
                .is_some_and(|rest| rest.starts_with('\\'))
        })
    })
}

/// The absolute and, when it succeeds, the canonical form of `path`, compared without regard to
/// letter case, with `/` read as `\` and without the `\\?\` prefix of canonical paths.
fn forms(path: &Path) -> Vec<String> {
    let text = |p: &Path| {
        let s = p.to_string_lossy().replace('/', "\\").to_lowercase();
        let s = s.strip_prefix(r"\\?\").map_or(s.clone(), str::to_owned);
        s.trim_end_matches('\\').to_owned()
    };
    let mut out = Vec::new();
    if let Ok(absolute) = std::path::absolute(path) {
        out.push(text(&absolute));
    } else {
        out.push(text(path));
    }
    if let Ok(canonical) = std::fs::canonicalize(path) {
        let canonical = text(&canonical);
        if !out.contains(&canonical) {
            out.push(canonical);
        }
    }
    out
}

/// The first `name` in the directories of `path` that is an executable file.
fn on_path(path: Option<&OsStr>, name: &str) -> Option<PathBuf> {
    std::env::split_paths(path?)
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(|dir| dir.join(name))
        .find(|candidate| is_executable(candidate))
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

/// The shell of one session: discovered once, on first use (C001-IF-012 §9).
#[derive(Debug)]
pub struct SessionShell {
    git_bash_path: Option<PathBuf>,
    env: HostEnv,
    found: OnceLock<Result<Shell, ShellNotFound>>,
}

impl SessionShell {
    /// The shell of a session with the `git_bash_path` option and the host environment `env`.
    #[must_use]
    pub fn new(git_bash_path: Option<PathBuf>, env: HostEnv) -> Self {
        Self {
            git_bash_path,
            env,
            found: OnceLock::new(),
        }
    }

    /// The located shell, or why there is none; the discovery runs on the first call only.
    ///
    /// # Errors
    ///
    /// [`ShellNotFound`] naming the locations searched.
    pub fn get(&self) -> Result<&Shell, &ShellNotFound> {
        self.found
            .get_or_init(|| locate(self.git_bash_path.as_deref(), &self.env))
            .as_ref()
    }
}
