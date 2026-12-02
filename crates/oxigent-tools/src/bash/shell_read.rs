//! A single-file shell read (C001-T-058; C001-REQ-0431): an allowed Bash command consisting of
//! one `cat`, `head`, `tail`, `sed -n`, `grep` or `rg` invocation on one file, with no pipe and no
//! redirection, that exited with code 0, counts as a read of that file for the Edit tool.

use std::path::{Path, PathBuf};

use oxigent_core::permission::bash::analyse;
use oxigent_core::permission::bash::model::{Analysis, Purpose};

/// The file a command reads by the rule, relative paths taken against `cwd`.
#[must_use]
pub fn file_read(command: &str, cwd: &Path) -> Option<PathBuf> {
    let Analysis::Parsed(subcommands) = analyse(command) else {
        return None;
    };
    let [only] = subcommands.as_slice() else {
        return None;
    };
    if !only.redirects.is_empty() {
        return None;
    }
    let words: Vec<&str> = only
        .stripped(Purpose::Restriction)?
        .iter()
        .map(|w| w.text.as_str())
        .collect();
    let (name, args) = words.split_first()?;
    // Options that take a value, per command.
    let valued: &[&str] = match *name {
        "head" | "tail" => &["-n", "-c"],
        "grep" | "rg" => &[
            "-e",
            "-f",
            "-m",
            "-A",
            "-B",
            "-C",
            "--max-count",
            "--regexp",
            "--file",
        ],
        "sed" => &["-e", "-f"],
        "cat" => &[],
        _ => return None,
    };
    if *name == "sed" && !args.contains(&"-n") {
        return None;
    }
    let mut operands = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i];
        if valued.contains(&a) {
            i += 2;
            continue;
        }
        if a.starts_with('-') && a.len() > 1 {
            i += 1;
            continue;
        }
        operands.push(a);
        i += 1;
    }
    // sed's script and grep's pattern come before the file.
    let files: &[&str] = match *name {
        "sed" | "grep" | "rg" => operands.get(1..).unwrap_or_default(),
        _ => &operands,
    };
    let [file] = files else {
        return None;
    };
    let file = oxigent_core::permission::bash::model::literal(file)?;
    let path = PathBuf::from(file);
    Some(if path.is_absolute() {
        path
    } else {
        cwd.join(path)
    })
}
