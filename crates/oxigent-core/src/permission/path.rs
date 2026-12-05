//! The two forms of a checked path (C001-IF-011 §8; C001-REQ-0738).
//!
//! - **Lexical form:** the absolute path with `.` and `..` resolved textually.
//! - **Resolved form:** `canonicalize` of an existing path; for a path that does not exist yet,
//!   the canonical deepest existing ancestor with the remaining components appended. When
//!   canonicalisation fails for another reason, there is no resolved form, and the path is then
//!   never approved through membership or an allow rule.
//!
//! Both forms are held as text with `/` separators (on Windows without the `\\?\` prefix of a
//! drive path and with an upper-case drive letter), the form patterns are matched against.

use std::io;
use std::path::{Component, Path, PathBuf};

/// The lexical and resolved forms of a path, as `/`-separated text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathForms {
    lexical: String,
    resolved: Option<String>,
}

impl PathForms {
    /// Forms given as text, for callers that computed them already.
    #[must_use]
    pub fn from_text(lexical: String, resolved: Option<String>) -> Self {
        Self { lexical, resolved }
    }

    /// The lexical form.
    #[must_use]
    pub fn lexical(&self) -> &str {
        &self.lexical
    }

    /// The resolved form, `None` when canonicalisation failed for a reason other than a missing
    /// path.
    #[must_use]
    pub fn resolved(&self) -> Option<&str> {
        self.resolved.as_deref()
    }
}

/// Both forms of `path`, relative paths taken against `base` (the primary working directory, or
/// the shell's current directory for Bash operands). Blocking: it reads the file system.
#[must_use]
pub fn forms(path: &Path, base: &Path) -> PathForms {
    let lexical = lexical(path, base);
    let resolved = resolved(&lexical).ok().map(|p| slash_text(&p));
    PathForms {
        lexical: slash_text(&lexical),
        resolved,
    }
}

/// The absolute form of `path` against `base`, `.` and `..` resolved textually; `..` never climbs
/// above the root.
#[must_use]
pub fn lexical(path: &Path, base: &Path) -> PathBuf {
    let joined = if path.is_absolute() || path.has_root() && cfg!(not(windows)) {
        path.to_path_buf()
    } else {
        base.join(path)
    };
    let components: Vec<Component<'_>> = joined.components().collect();
    let last = components
        .iter()
        .rposition(|c| matches!(c, Component::Normal(_)));
    let mut out = PathBuf::new();
    for (i, component) in components.iter().enumerate() {
        match component {
            Component::Prefix(_) | Component::RootDir => out.push(component.as_os_str()),
            Component::Normal(name) if cfg!(windows) => {
                out.push(windows_name(&name.to_string_lossy(), Some(i) == last));
            }
            Component::Normal(_) => out.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                if out.file_name().is_some() {
                    out.pop();
                }
            }
        }
    }
    out
}

/// A Windows path component as Windows opens it (C001-IF-011 §8 "Text of the forms", name
/// normalisation; defect D-033): the stream suffix from the first `:` removed, then the trailing
/// dots and spaces of the last component, or one trailing dot of any other. A component made only
/// of dots and spaces is kept as written.
#[must_use]
pub fn windows_name(name: &str, last: bool) -> String {
    if name.chars().all(|c| c == '.' || c == ' ') {
        return name.to_owned();
    }
    let name = name.split(':').next().unwrap_or(name);
    let trimmed = if last {
        name.trim_end_matches(['.', ' '])
    } else {
        name.strip_suffix('.').unwrap_or(name)
    };
    trimmed.to_owned()
}

/// The resolved form of an absolute, lexically clean path.
///
/// # Errors
///
/// The canonicalisation error of the deepest existing ancestor, when it fails for a reason other
/// than a missing path.
pub fn resolved(lexical: &Path) -> io::Result<PathBuf> {
    let mut existing = lexical;
    let mut rest = Vec::new();
    loop {
        match std::fs::canonicalize(existing) {
            Ok(canonical) => {
                let mut out = canonical;
                for name in rest.iter().rev() {
                    out.push(name);
                }
                return Ok(out);
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let (Some(parent), Some(name)) = (existing.parent(), existing.file_name()) else {
                    return Err(e);
                };
                rest.push(name.to_os_string());
                existing = parent;
            }
            Err(e) => return Err(e),
        }
    }
}

/// `path` as `/`-separated text: on Windows `\` becomes `/`, the `\\?\` prefix of a drive path is
/// removed and the drive letter upper-cased. A path that is not valid Unicode is encoded lossily.
#[must_use]
pub fn slash_text(path: &Path) -> String {
    let text = path.to_string_lossy();
    if !cfg!(windows) {
        return text.into_owned();
    }
    let text = text
        .strip_prefix(r"\\?\")
        .filter(|rest| is_drive(rest))
        .unwrap_or(&text);
    let mut out = text.replace('\\', "/");
    if is_drive(&out) {
        out[..1].make_ascii_uppercase();
    }
    out
}

fn is_drive(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// Maps a Git Bash path `/c/dir` to `C:\dir` (C001-REQ-0525); `None` for any other text.
#[must_use]
pub fn from_git_bash(text: &str) -> Option<String> {
    let rest = text.strip_prefix('/')?;
    let mut chars = rest.chars();
    let drive = chars.next().filter(char::is_ascii_alphabetic)?;
    let tail = chars.as_str();
    if !(tail.is_empty() || tail.starts_with('/')) {
        return None;
    }
    let tail = tail.strip_prefix('/').unwrap_or(tail).replace('/', "\\");
    Some(format!("{}:\\{tail}", drive.to_ascii_uppercase()))
}

#[cfg(test)]
mod tests {
    use super::windows_name;

    /// Each Windows name form of C001-IF-011 §8 "Text of the forms" (defect D-033).
    #[test]
    fn windows_names_are_written_as_windows_opens_them() {
        let rows = [
            ("a.txt:s", true, "a.txt"),
            (".git::$INDEX_ALLOCATION", false, ".git"),
            (".claude.", false, ".claude"),
            (".claude..", false, ".claude."),
            (".mcp.json ", true, ".mcp.json"),
            (".mcp.json. .", true, ".mcp.json"),
            (".mcp.json...", true, ".mcp.json"),
            ("notes.txt.", true, "notes.txt"),
            ("dir ", false, "dir "),
            ("...", true, "..."),
            (". .", false, ". ."),
            ("plain", true, "plain"),
        ];
        for (name, last, expected) in rows {
            assert_eq!(windows_name(name, last), expected, "{name:?} last {last}");
        }
    }

    /// Both forms of a Windows path carry the normalised names.
    #[cfg(windows)]
    #[test]
    fn both_forms_are_normalised_on_windows() {
        let base = std::env::temp_dir();
        let forms = super::forms(std::path::Path::new(r".claude.\settings.json:x"), &base);
        assert!(
            forms.lexical().ends_with("/.claude/settings.json"),
            "{}",
            forms.lexical()
        );
        let resolved = forms.resolved().unwrap();
        assert!(resolved.ends_with("/.claude/settings.json"), "{resolved}");
    }
}
