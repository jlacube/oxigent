//! The built-in read-only command set (C001-IF-011 §5; C001-REQ-0733, C001-REQ-0734) and the
//! network `git` forms kept out of it (§7; C001-REQ-0735).
//!
//! [`read_only_operands`] decides by command name and options alone and returns the path
//! operands, as literal text, that must lie inside the working directories for the subcommand to
//! be read-only; the caller checks them (C001-IF-011 §8). Redirection targets are not operands:
//! §4.6 checks them as file accesses (`super::redirect`).

use super::model::{Kind, Purpose, SubCommand, Word, path_literal};

/// Subcommands longer than this many characters are never read-only.
pub const MAX_READ_ONLY_CHARS: usize = 10_000;

/// Commands whose every operand is a path.
const ALL_OPERANDS: [&str; 15] = [
    "ls", "cat", "head", "tail", "wc", "stat", "file", "du", "realpath", "readlink", "basename",
    "dirname", "nl", "cmp", "diff",
];

/// Commands without path operands.
const NO_OPERANDS: [&str; 12] = [
    "echo", "printf", "pwd", "true", "false", "test", "[", "which", "type", "whoami", "id", "uname",
];

/// `git` subcommands that are read-only with any options but the excluded ones.
const GIT_READ_ONLY: [&str; 14] = [
    "status",
    "log",
    "show",
    "diff",
    "blame",
    "shortlog",
    "describe",
    "rev-parse",
    "rev-list",
    "ls-files",
    "ls-tree",
    "cat-file",
    "merge-base",
    "grep",
];

/// The network `git` forms of C001-IF-011 §7, never read-only: (subcommand, first argument or
/// option that makes it a network form; `None` for every form).
pub const NETWORK_GIT: [(&str, Option<&str>); 11] = [
    ("fetch", None),
    ("pull", None),
    ("push", None),
    ("clone", None),
    ("ls-remote", None),
    ("remote", Some("update")),
    ("remote", Some("show")),
    ("remote", Some("prune")),
    ("submodule", None),
    ("archive", Some("--remote")),
    ("send-email", None),
];

/// The path operands of `sub` when its name and options make it read-only, as
/// [`path_literal`](super::model::path_literal) gives them (a leading `~` stands for the session's
/// `HOME`); `None` when it is not read-only whatever its operands. The caller approves
/// the subcommand only when every returned path lies inside the working directories.
#[must_use]
pub fn read_only_operands(sub: &SubCommand) -> Option<Vec<String>> {
    if sub.text.chars().count() > MAX_READ_ONLY_CHARS {
        return None;
    }
    // An evaluating subcommand or construct is never read-only (C001-IF-011 §5 items 2 to 4;
    // defects D-023, D-027).
    if sub.kind != Kind::Simple {
        return None;
    }
    // Assignments other than safe literal ones (PATH and IFS among them) exclude it.
    let words = sub.stripped(Purpose::Approval)?;
    // A UNC operand on Windows, also as written (unquoted, bash would unescape `\\host` to `\host`).
    if cfg!(windows) && words.iter().any(|w| is_unc(&w.text)) {
        return None;
    }
    // A process substitution word is a pipe, no path operand (§5 "Literal words"; D-025). A `~`
    // that cannot be resolved counts as outside the working directories (§8 "`~` in Bash words";
    // D-022): the subcommand is not read-only.
    let words: Vec<String> = words
        .iter()
        .filter(|w| !w.substitution)
        .map(|w: &Word| path_literal(&w.text))
        .collect::<Option<_>>()?;
    let (name, args) = words.split_first()?;
    let paths = match name.as_str() {
        n if ALL_OPERANDS.contains(&n) => operands(args),
        n if NO_OPERANDS.contains(&n) => Vec::new(),
        "tree" => without(args, &["-o"], &[])?,
        "sort" => without(args, &["-o"], &["--output", "--compress-program"])?,
        "uniq" => {
            let ops = operands(args);
            if ops.len() > 1 {
                return None;
            }
            ops
        }
        "cut" => operands(args),
        "tr" => Vec::new(),
        "grep" | "egrep" | "fgrep" => after_pattern(args)?,
        "rg" => {
            without(args, &["-z"], &["--pre", "--pre-glob", "--search-zip"])?;
            after_pattern(args)?
        }
        "find" => find(args)?,
        "cd" => vec![
            operands(args)
                .into_iter()
                .next()
                .unwrap_or_else(|| "~".to_owned()),
        ],
        "date" => {
            without(args, &["-s"], &["--set"])?;
            Vec::new()
        }
        "git" => git(args)?,
        _ => return None,
    };
    if cfg!(windows) && paths.iter().any(|p| is_unc(p)) {
        return None;
    }
    Some(paths)
}

/// Whether `sub` is a network `git` form of §7.
#[must_use]
pub fn is_network_git(sub: &SubCommand) -> bool {
    let Some(words) = sub.stripped(Purpose::Restriction) else {
        return false;
    };
    let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    let Some(("git", rest)) = texts.split_first().map(|(n, r)| (*n, r)) else {
        return false;
    };
    let Some(index) = git_subcommand_index(rest) else {
        return false;
    };
    let (subcommand, args) = (rest[index], &rest[index + 1..]);
    NETWORK_GIT.iter().any(|(name, form)| {
        *name == subcommand
            && form.is_none_or(|f| {
                args.first() == Some(&f) || (f.starts_with("--") && args.contains(&f))
            })
    })
}

/// Operands: words that are not options; after `--`, every word.
fn operands(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut options_done = false;
    for arg in args {
        if !options_done && arg == "--" {
            options_done = true;
        } else if options_done || !arg.starts_with('-') || arg == "-" {
            out.push(arg.clone());
        }
    }
    out
}

/// The operands of `args`, `None` when an excluded short option (exact, or with an attached
/// value) or long option (exact or `--name=value`) is present.
fn without(args: &[String], short: &[&str], long: &[&str]) -> Option<Vec<String>> {
    let excluded = args.iter().take_while(|a| *a != "--").any(|arg| {
        short
            .iter()
            .any(|s| arg == s || (arg.starts_with(s) && !arg.starts_with("--")))
            || long.iter().any(|l| {
                arg == l
                    || arg
                        .strip_prefix(l)
                        .is_some_and(|rest| rest.starts_with('='))
            })
    });
    (!excluded).then(|| operands(args))
}

/// `grep` and `rg` path operands: the operands after the pattern, plus the file of `-f FILE`.
/// The pattern is the first operand unless `-e`, `--regexp`, `-f` or `--file` supplies it.
fn after_pattern(args: &[String]) -> Option<Vec<String>> {
    let mut paths = Vec::new();
    let mut pattern_given = false;
    let mut positional = Vec::new();
    let mut iter = args.iter();
    let mut options_done = false;
    while let Some(arg) = iter.next() {
        if options_done || !arg.starts_with('-') || arg == "-" {
            positional.push(arg.clone());
        } else if arg == "--" {
            options_done = true;
        } else if arg == "-e" || arg == "--regexp" {
            iter.next()?;
            pattern_given = true;
        } else if arg.starts_with("--regexp=") || (arg.starts_with("-e") && arg.len() > 2) {
            pattern_given = true;
        } else if arg == "-f" || arg == "--file" {
            paths.push(iter.next()?.clone());
            pattern_given = true;
        } else if let Some(file) = arg.strip_prefix("--file=") {
            paths.push(file.to_owned());
            pattern_given = true;
        } else if let Some(file) = arg.strip_prefix("-f").filter(|f| !f.is_empty()) {
            paths.push(file.to_owned());
            pattern_given = true;
        }
    }
    let skip = usize::from(!pattern_given);
    paths.extend(positional.into_iter().skip(skip));
    Some(paths)
}

/// `find` starting points (the working directory when none), unless an excluded action is used.
fn find(args: &[String]) -> Option<Vec<String>> {
    const EXCLUDED: [&str; 9] = [
        "-delete", "-exec", "-execdir", "-ok", "-okdir", "-fprint", "-fprint0", "-fprintf", "-fls",
    ];
    if args.iter().any(|a| EXCLUDED.contains(&a.as_str())) {
        return None;
    }
    // Leading options of find itself (-H, -L, -P, -D…, -O…) precede the starting points.
    let start = args
        .iter()
        .position(|a| {
            !matches!(a.as_str(), "-H" | "-L" | "-P")
                && !a.starts_with("-D")
                && !a.starts_with("-O")
        })
        .unwrap_or(args.len());
    let points: Vec<String> = args[start..]
        .iter()
        .take_while(|a| !a.starts_with('-') && *a != "(" && *a != "!")
        .cloned()
        .collect();
    Some(if points.is_empty() {
        vec![".".to_owned()]
    } else {
        points
    })
}

/// The index of the `git` subcommand in the words after `git`, skipping global options.
fn git_subcommand_index<S: AsRef<str>>(args: &[S]) -> Option<usize> {
    let mut i = 0;
    while let Some(arg) = args.get(i).map(AsRef::as_ref) {
        if !arg.starts_with('-') {
            return Some(i);
        }
        // Global options with a separate value.
        i += if matches!(
            arg,
            "-C" | "-c"
                | "--config-env"
                | "--exec-path"
                | "--git-dir"
                | "--work-tree"
                | "--namespace"
        ) && !arg.contains('=')
        {
            2
        } else {
            1
        };
    }
    None
}

/// `git` read-only forms of §5: the path operands (`-C <dir>` and the subcommand's operands).
fn git(args: &[String]) -> Option<Vec<String>> {
    const GLOBAL_EXCLUDED: [&str; 6] = [
        "-c",
        "--config-env",
        "--exec-path",
        "--git-dir",
        "--work-tree",
        "--namespace",
    ];
    const OPTIONS_EXCLUDED: [&str; 4] = ["--output", "--ext-diff", "-O", "--open-files-in-pager"];
    let index = git_subcommand_index(args)?;
    let mut paths = Vec::new();
    let mut i = 0;
    while i < index {
        let arg = args[i].as_str();
        if GLOBAL_EXCLUDED
            .iter()
            .any(|g| arg == *g || arg.strip_prefix(g).is_some_and(|r| r.starts_with('=')))
        {
            return None;
        }
        if arg == "-C" {
            paths.push(args.get(i + 1)?.clone());
            i += 2;
        } else {
            i += 1;
        }
    }
    let (subcommand, rest) = (args[index].as_str(), &args[index + 1..]);
    let excluded = rest.iter().take_while(|a| *a != "--").any(|arg| {
        OPTIONS_EXCLUDED.iter().any(|o| {
            arg == o
                || arg.strip_prefix(o).is_some_and(|r| r.starts_with('='))
                || (*o == "-O" && arg.starts_with("-O"))
        })
    });
    if excluded {
        return None;
    }
    let first = rest.first().map(String::as_str);
    let read_only = match subcommand {
        s if GIT_READ_ONLY.contains(&s) => true,
        "reflog" => first.is_none() || first == Some("show"),
        "branch" => listing_only(
            rest,
            &[
                "-a",
                "-r",
                "-v",
                "-vv",
                "--list",
                "--show-current",
                "--color",
                "--no-color",
            ],
            &[
                "--contains",
                "--merged",
                "--no-merged",
                "--sort",
                "--format",
            ],
            "--list",
        ),
        "tag" => listing_only(
            rest,
            &["-l", "--list"],
            &["-n", "--contains", "--points-at", "--sort", "--format"],
            "-l",
        ),
        "remote" => first.is_none() || (rest.len() == 1 && first == Some("-v")),
        "config" => {
            const READS: [&str; 5] = ["--get", "--get-all", "--get-regexp", "--list", "-l"];
            const WRITES: [&str; 9] = [
                "--add",
                "--unset",
                "--unset-all",
                "--replace-all",
                "--rename-section",
                "--remove-section",
                "-e",
                "--edit",
                "--set",
            ];
            rest.iter().any(|a| READS.contains(&a.as_str()))
                && !rest.iter().any(|a| {
                    WRITES
                        .iter()
                        .any(|w| a == w || a.starts_with(&format!("{w}=")))
                })
        }
        "stash" | "worktree" => {
            let allowed: &[&str] = if subcommand == "stash" {
                &["list", "show"]
            } else {
                &["list"]
            };
            first.is_some_and(|f| allowed.contains(&f))
        }
        _ => false,
    };
    if !read_only {
        return None;
    }
    paths.extend(operands(rest).into_iter().skip(usize::from(
        matches!(subcommand, "reflog" | "stash" | "worktree") && first.is_some(),
    )));
    Some(paths)
}

/// Whether `args` hold only the listed flags and valued options (value attached with `=` or in
/// the next word); after `patterns_after` or `--list`, non-option words are patterns, not
/// operands that create something.
fn listing_only(args: &[String], flags: &[&str], valued: &[&str], patterns_after: &str) -> bool {
    let mut listing = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let a = arg.as_str();
        if a == patterns_after || a == "--list" {
            listing = true;
        } else if flags.contains(&a) {
        } else if valued.contains(&a) {
            if iter.next().is_none() && a != "--contains" && a != "-n" {
                return false;
            }
        } else if valued.iter().any(|v| {
            a.strip_prefix(v).is_some_and(|r| {
                r.starts_with('=')
                    || (*v == "-n" && !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit()))
            })
        }) {
        } else if a.starts_with('-') || !listing {
            return false;
        }
    }
    true
}

/// A UNC path: `\\host\share` or `//host/share`.
pub(crate) fn is_unc(path: &str) -> bool {
    path.starts_with(r"\\") || path.starts_with("//")
}
