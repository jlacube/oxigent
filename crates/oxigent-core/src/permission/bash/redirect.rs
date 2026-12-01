//! Redirection targets and `tee` operands as file accesses (C001-IF-011 §4.6; C001-REQ-0736).
//!
//! Each file operand of `<` (read), `>`, `>>`, `>|`, `&>`, `&>>`, `N>`, `N>>` (write), `<>` (read
//! and write) and each operand of `tee` (write) is checked by the caller as a Read or Edit call on
//! that path. `/dev/null`, `/dev/stdout`, `/dev/stderr`, file-descriptor duplications and
//! here-documents are not file accesses. A target whose value cannot be known before the command
//! runs (an expansion or a glob character) is [`FileAccess::Unresolvable`]: ask outcome.

use super::model::{Purpose, SubCommand, literal};

/// How a file is accessed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// Read, checked as a Read call.
    Read,
    /// Written, checked as an Edit call.
    Write,
    /// Read and written (`<>`), checked as both.
    ReadWrite,
}

/// One file access of a subcommand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileAccess {
    /// A path, as literal text (a leading `~` kept).
    Path {
        /// The target.
        path: String,
        /// How it is accessed.
        access: Access,
    },
    /// A target that cannot be resolved before the command runs, as written.
    Unresolvable {
        /// The target as written.
        target: String,
    },
}

const NOT_FILES: [&str; 3] = ["/dev/null", "/dev/stdout", "/dev/stderr"];

/// The file accesses of `sub`: its redirections, then the operands of `tee`.
#[must_use]
pub fn file_accesses(sub: &SubCommand) -> Vec<FileAccess> {
    let mut out = Vec::new();
    for (op, target) in &sub.redirects {
        let Some(access) = access_of(op, target) else {
            continue;
        };
        push(&mut out, target, access);
    }
    if let Some(words) = sub.stripped(Purpose::Restriction)
        && words.first().is_some_and(|w| w.text == "tee")
    {
        let mut options_done = false;
        for word in &words[1..] {
            let text = word.text.as_str();
            if !options_done && text == "--" {
                options_done = true;
            } else if options_done || !text.starts_with('-') {
                push(&mut out, text, Access::Write);
            }
        }
    }
    out
}

fn push(out: &mut Vec<FileAccess>, target: &str, access: Access) {
    match literal(target) {
        Some(path) if NOT_FILES.contains(&path.as_str()) => {}
        Some(path) => out.push(FileAccess::Path { path, access }),
        None => out.push(FileAccess::Unresolvable {
            target: target.to_owned(),
        }),
    }
}

/// The access of a redirection operator, `None` when it names no file.
fn access_of(op: &str, target: &str) -> Option<Access> {
    // A process substitution `<(…)` or `>(…)` as a redirection target is not a file.
    if target.starts_with('(') {
        return None;
    }
    let op = op.trim_start_matches(|c: char| c.is_ascii_digit());
    match op {
        "<" => Some(Access::Read),
        ">" | ">>" | ">|" | "&>" | "&>>" => Some(Access::Write),
        "<>" => Some(Access::ReadWrite),
        // `>&word` with a file name (not a descriptor or `-`) writes the file, as `&>` does.
        ">&" if !target.is_empty()
            && target != "-"
            && !target.bytes().all(|b| b.is_ascii_digit()) =>
        {
            Some(Access::Write)
        }
        _ => None, // `<&`, `>&N`, here-documents, here-strings, process substitutions
    }
}
