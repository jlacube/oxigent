//! Path forms of directory reports (C001-T-052; C001-IF-012 §9 step 3, C001-REQ-0525).
//!
//! On Linux and macOS a report is the path as its bytes are. On Windows it must be UTF-8: a Git
//! Bash drive form (`/c/dir`, `/c`) maps to the drive form (`C:\dir`, `C:\`); in any other content
//! each `/` reads as `\` (`C:/dir` to `C:\dir`, `//server/share` to `\\server\share`); the result
//! must be an absolute Windows path. A mount form such as `/tmp/w` or `/usr/bin` has no drive
//! letter and is not a directory report.

use std::path::PathBuf;

/// The directory a report's content names, when it is an absolute path in the platform's form.
#[must_use]
pub fn report_path(content: &[u8]) -> Option<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let path = PathBuf::from(std::ffi::OsStr::from_bytes(content));
        path.is_absolute().then_some(path)
    }
    #[cfg(not(unix))]
    {
        let text = std::str::from_utf8(content).ok()?;
        let windows = windows_form(text)?;
        let path = PathBuf::from(windows);
        path.is_absolute().then_some(path)
    }
}

/// The Windows form of a report text: the Git Bash drive form mapped, every `/` read as `\`.
#[must_use]
pub fn windows_form(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    // `/c` or `/c/...`: a Git Bash drive form.
    if bytes.len() >= 2
        && bytes[0] == b'/'
        && bytes[1].is_ascii_alphabetic()
        && (bytes.len() == 2 || bytes[2] == b'/')
    {
        let drive = (bytes[1] as char).to_ascii_uppercase();
        let rest = &text[2..];
        let rest = if rest.is_empty() { "/" } else { rest };
        return Some(format!("{drive}:{}", rest.replace('/', "\\")));
    }
    if text.starts_with('/') && !text.starts_with("//") {
        // A mount form (`/tmp/w`, `/usr/bin`): only the shell's mount table could map it.
        return None;
    }
    Some(text.replace('/', "\\"))
}

/// The form of `path` the shell opens as given: on Windows with `/` separators.
#[must_use]
pub fn shell_form(path: &std::path::Path) -> String {
    let text = path.display().to_string();
    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text
    }
}
