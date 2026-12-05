//! Redirection targets and `tee` operands as file accesses (C001-IF-011 §4.6; C001-REQ-0736).
//!
//! Each file operand of `<` (read), `>`, `>>`, `>|`, `&>`, `&>>`, `N>`, `N>>` (write), `<>` (read
//! and write) and each operand of `tee` (write) is checked by the caller as a Read or Edit call on
//! that path. `/dev/null`, `/dev/stdout`, `/dev/stderr`, file-descriptor duplications and
//! here-documents are not file accesses. A target whose value cannot be known before the command
//! runs (an expansion or a glob character) is [`FileAccess::Unresolvable`]: ask outcome.

use super::model::{Purpose, SubCommand, literal, path_literal};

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
    /// A path, as [`path_literal`] gives it: a leading `~` stands for the session's `HOME`.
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
        // `[N]>&WORD` and `[N]<&WORD` are decided on the value of WORD (C001-IF-011 §4.6;
        // defect D-037): digits, digits and `-` (the move form) and `-` alone are duplications;
        // any other literal value after `>&` is a write of that file; `<&` opens no file; a WORD
        // that is not literal cannot be resolved.
        let bare = op.trim_start_matches(|c: char| c.is_ascii_digit());
        if bare == ">&" || bare == "<&" {
            match literal(target) {
                None => out.push(FileAccess::Unresolvable {
                    target: target.clone(),
                }),
                Some(value) if is_duplication(&value) => {}
                Some(_) if bare == ">&" => push(&mut out, target, Access::Write),
                Some(_) => {}
            }
            continue;
        }
        let Some(access) = access_of(op, target) else {
            continue;
        };
        push(&mut out, target, access);
    }
    if let Some(words) = sub.stripped(Purpose::Restriction)
        && words.first().is_some_and(|w| w.text == "tee")
    {
        let mut options_done = false;
        // A `tee` run by a bare `xargs` writes files that `xargs` reads from standard input
        // (§4.6 "`tee` run by `xargs`"; defect D-026).
        if sub.runs_under_xargs() {
            out.push(FileAccess::Unresolvable {
                target: "the operands that xargs reads".to_owned(),
            });
        }
        // A process substitution word is a pipe, not a file (§5 "Literal words"; D-025).
        for word in words[1..].iter().filter(|w| !w.substitution) {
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
    // A `~` the session's `HOME` cannot resolve is unresolvable (§8 "`~` in Bash words"; D-022).
    match path_literal(target) {
        Some(path) if NOT_FILES.contains(&path.as_str()) => {}
        // Targets the shell does not open as files (C001-IF-011 §4.6; defect D-032): a network
        // connection bash opens itself, and zsh's clobber form `>!`, whose `!` a bash parser
        // reads as the target.
        Some(path)
            if path == "!" || path.starts_with("/dev/tcp/") || path.starts_with("/dev/udp/") =>
        {
            out.push(FileAccess::Unresolvable {
                target: target.to_owned(),
            });
        }
        Some(path) => out.push(FileAccess::Path { path, access }),
        None => out.push(FileAccess::Unresolvable {
            target: target.to_owned(),
        }),
    }
}

/// Whether the value of a `>&` or `<&` WORD is a duplication: digits, digits followed by `-`, or
/// `-` alone.
fn is_duplication(value: &str) -> bool {
    let digits = value.strip_suffix('-').unwrap_or(value);
    value == "-" || (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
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
