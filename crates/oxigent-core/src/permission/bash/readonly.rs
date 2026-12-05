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

/// Commands whose every operand is a path, without options of their own in the table.
const ALL_OPERANDS: [&str; 9] = [
    "cat", "head", "tail", "stat", "readlink", "basename", "dirname", "nl", "cmp",
];

/// Commands without path operands.
const NO_OPERANDS: [&str; 10] = [
    "echo", "printf", "pwd", "true", "false", "which", "type", "whoami", "id", "uname",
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
/// [`path_literal`] gives them (a leading `~` stands for the session's
/// `HOME`); `None` when it is not read-only whatever its operands. The caller approves
/// the subcommand only when every returned path lies inside the working directories.
#[must_use]
pub fn read_only_operands(sub: &SubCommand) -> Option<Vec<String>> {
    if sub.text.chars().count() > MAX_READ_ONLY_CHARS {
        return None;
    }
    // An evaluating subcommand or construct is never read-only (C001-IF-011 §5 items 2 to 4;
    // defects D-023, D-027), nor one run by a bare `xargs` (§4.3 "`xargs`"; D-026).
    if sub.kind != Kind::Simple || sub.runs_under_xargs() {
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
        n if ALL_OPERANDS.contains(&n) => scan(args, &Table::NONE)?.all(),
        n if NO_OPERANDS.contains(&n) => Vec::new(),
        "ls" => {
            let s = scan(
                args,
                &Table {
                    short_flags: "LR",
                    long_flags: &["dereference", "recursive"],
                    ..Table::NONE
                },
            )?;
            // `-L` with `-R`: links followed below a directory operand (D-026).
            if s.has(&['L'], &["dereference"]) && s.has(&['R'], &["recursive"]) {
                return None;
            }
            s.all_or_dot()
        }
        "wc" => scan(
            args,
            &Table {
                long_excluded: &["files0-from"],
                ..Table::NONE
            },
        )?
        .all(),
        "file" => scan(
            args,
            &Table {
                short_paths: "m",
                long_paths: &["magic-file"],
                short_excluded: "fC",
                long_excluded: &["files-from", "compile"],
                ..Table::NONE
            },
        )?
        .all(),
        "du" => scan(
            args,
            &Table {
                short_paths: "X",
                long_paths: &["exclude-from"],
                short_excluded: "L",
                long_excluded: &["files0-from", "dereference"],
                others: &["exclude"],
                ..Table::NONE
            },
        )?
        .all_or_dot(),
        "realpath" => scan(
            args,
            &Table {
                long_paths: &["relative-to", "relative-base"],
                ..Table::NONE
            },
        )?
        .all(),
        "tree" => scan(
            args,
            &Table {
                long_paths: &["gitfile", "infofile"],
                short_excluded: "oRl",
                others: &["info"],
                ..Table::NONE
            },
        )?
        .all_or_dot(),
        "diff" => {
            let s = scan(
                args,
                &Table {
                    short_paths: "X",
                    long_paths: &["from-file", "to-file", "exclude-from"],
                    short_flags: "r",
                    long_flags: &["recursive", "no-dereference"],
                    others: &["exclude"],
                    ..Table::NONE
                },
            )?;
            if s.has(&['r'], &["recursive"]) && !s.has(&[], &["no-dereference"]) {
                return None;
            }
            s.all()
        }
        "sort" => scan(
            args,
            &Table {
                long_paths: &["random-source"],
                short_excluded: "oT",
                long_excluded: &[
                    "output",
                    "compress-program",
                    "temporary-directory",
                    "files0-from",
                ],
                short_valued: "kStz",
                long_valued: &["key", "buffer-size", "field-separator", "parallel"],
                ..Table::NONE
            },
        )?
        .all(),
        "uniq" => {
            let ops = scan(args, &Table::NONE)?.all();
            if ops.len() > 1 {
                return None;
            }
            ops
        }
        "cut" => scan(args, &Table::NONE)?.all(),
        "tr" => Vec::new(),
        "grep" | "egrep" | "fgrep" => {
            let s = scan(
                args,
                &Table {
                    short_paths: "f",
                    long_paths: &["file", "exclude-from"],
                    short_excluded: "RS",
                    long_excluded: &["dereference-recursive"],
                    short_flags: "r",
                    long_flags: &["recursive"],
                    short_valued: "edABCm",
                    long_valued: &[
                        "regexp",
                        "directories",
                        "after-context",
                        "before-context",
                        "context",
                        "max-count",
                    ],
                    others: &["exclude"],
                },
            )?;
            let recursive = s.has(&['r'], &["recursive"])
                || s.value_of('d', "directories").as_deref() == Some("recurse");
            s.after_pattern(recursive)
        }
        "rg" => {
            let s = scan(
                args,
                &Table {
                    short_paths: "f",
                    long_paths: &["file", "ignore-file"],
                    short_excluded: "zL",
                    long_excluded: &["pre", "pre-glob", "search-zip", "hostname-bin", "follow"],
                    long_flags: &["files", "type-list"],
                    short_valued: "egtTAB",
                    long_valued: &["regexp", "glob", "type", "type-not"],
                    others: &["ignore"],
                    ..Table::NONE
                },
            )?;
            if s.has(&[], &["files", "type-list"]) {
                s.all_or_dot()
            } else {
                s.after_pattern(true)
            }
        }
        "find" => find(args)?,
        "test" | "[" => test_operands(args)?,
        "cd" => vec![
            scan(args, &Table::NONE)?
                .operands
                .into_iter()
                .next()
                .unwrap_or_else(|| "~".to_owned()),
        ],
        "date" => {
            scan(
                args,
                &Table {
                    short_paths: "fr",
                    long_paths: &["file", "reference"],
                    short_excluded: "s",
                    long_excluded: &["set"],
                    short_valued: "d",
                    long_valued: &["date"],
                    ..Table::NONE
                },
            )?
            .paths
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

/// The options of one row of the §5 table, for [`scan`].
struct Table<'a> {
    /// One-letter options whose value is a path operand (third column).
    short_paths: &'a str,
    /// Long options whose value is a path operand (third column).
    long_paths: &'a [&'a str],
    /// Excluded one-letter options (fourth column).
    short_excluded: &'a str,
    /// Excluded long options (fourth column).
    long_excluded: &'a [&'a str],
    /// One-letter flags whose presence a rule of the row reads.
    short_flags: &'a str,
    /// Long flags whose presence a rule of the row reads.
    long_flags: &'a [&'a str],
    /// Other one-letter options that take a value, so that the value is no operand.
    short_valued: &'a str,
    /// Other long options that take a value.
    long_valued: &'a [&'a str],
    /// Full names of other long options of the command, which no prefix rule turns into a
    /// listed one (`--exclude` is not `--exclude-from`).
    others: &'a [&'a str],
}

impl Table<'_> {
    const NONE: Table<'static> = Table {
        short_paths: "",
        long_paths: &[],
        short_excluded: "",
        long_excluded: &[],
        short_flags: "",
        long_flags: &[],
        short_valued: "",
        long_valued: &[],
        others: &[],
    };
}

/// What [`scan`] found in the words of a subcommand.
#[derive(Debug, Default)]
struct Scanned {
    /// Operands: the words that are no option or option value, every word after `--`.
    operands: Vec<String>,
    /// The values of the options whose value is a path operand.
    paths: Vec<String>,
    /// The listed one-letter options present, with their values.
    short: Vec<(char, Option<String>)>,
    /// The listed long options present (full names), with their values.
    long: Vec<(String, Option<String>)>,
}

impl Scanned {
    fn has(&self, short: &[char], long: &[&str]) -> bool {
        self.short.iter().any(|(c, _)| short.contains(c))
            || self.long.iter().any(|(l, _)| long.contains(&l.as_str()))
    }

    fn value_of(&self, short: char, long: &str) -> Option<String> {
        self.short
            .iter()
            .find(|(c, _)| *c == short)
            .and_then(|(_, v)| v.clone())
            .or_else(|| {
                self.long
                    .iter()
                    .find(|(l, _)| l == long)
                    .and_then(|(_, v)| v.clone())
            })
    }

    /// Every operand and option path.
    fn all(self) -> Vec<String> {
        let mut out = self.paths;
        out.extend(self.operands);
        out
    }

    /// [`Scanned::all`], with the implicit operand `.` when there is no operand (§5 "Implicit
    /// operand"; defect D-026).
    fn all_or_dot(mut self) -> Vec<String> {
        if self.operands.is_empty() {
            self.operands.push(".".to_owned());
        }
        self.all()
    }

    /// The `grep` and `rg` path operands: the operands after the pattern, which is the first
    /// operand unless `-e`, `--regexp`, `-f` or `--file` gives it; `.` when there is none and
    /// `implicit` holds.
    fn after_pattern(mut self, implicit: bool) -> Vec<String> {
        let given = self.has(&['e', 'f'], &["regexp", "file"]);
        if !given && !self.operands.is_empty() {
            self.operands.remove(0);
        }
        if implicit {
            self.all_or_dot()
        } else {
            self.all()
        }
    }
}

/// The words after a command name read in every spelling of options (C001-IF-011 §5 "Spellings of
/// options"; defect D-029): grouped one-letter options before `--`, a value attached to its letter
/// or in the next word, a long option by a unique prefix with its value after `=` or in the next
/// word. `None` when an excluded option is present. A letter inside another option's attached
/// value counts too, which can only exclude the subcommand or add a path operand.
fn scan(args: &[String], table: &Table<'_>) -> Option<Scanned> {
    let mut out = Scanned::default();
    let listed_long: Vec<&str> = table
        .long_paths
        .iter()
        .chain(table.long_excluded)
        .chain(table.long_flags)
        .chain(table.long_valued)
        .copied()
        .collect();
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        i += 1;
        if arg == "--" {
            out.operands.extend(args[i..].iter().cloned());
            break;
        }
        if let Some(long) = arg.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((n, v)) => (n, Some(v.to_owned())),
                None => (long, None),
            };
            let exact = listed_long.contains(&name) || table.others.contains(&name);
            let matched: Vec<&str> = listed_long
                .iter()
                .filter(|l| **l == name || (!exact && !name.is_empty() && l.starts_with(name)))
                .copied()
                .collect();
            let takes_value = matched
                .iter()
                .any(|l| table.long_paths.contains(l) || table.long_valued.contains(l));
            let value = match value {
                Some(v) => Some(v),
                None if takes_value => {
                    let next = args.get(i).cloned();
                    i += 1;
                    next
                }
                None => None,
            };
            for l in matched {
                if table.long_excluded.contains(&l) {
                    return None;
                }
                if table.long_paths.contains(&l) {
                    out.paths.push(value.clone()?);
                }
                out.long.push((l.to_owned(), value.clone()));
            }
            continue;
        }
        let Some(group) = arg.strip_prefix('-').filter(|g| !g.is_empty()) else {
            out.operands.push(arg.clone());
            continue;
        };
        let mut consumed_next = false;
        for (at, c) in group.char_indices() {
            if table.short_excluded.contains(c) {
                return None;
            }
            let path = table.short_paths.contains(c);
            if path || table.short_valued.contains(c) {
                let rest = &group[at + c.len_utf8()..];
                let value = if rest.is_empty() {
                    let next = args.get(i).cloned();
                    if !consumed_next {
                        consumed_next = true;
                        i += 1;
                    }
                    next
                } else {
                    Some(rest.to_owned())
                };
                if path {
                    out.paths.push(value.clone()?);
                }
                out.short.push((c, value));
            } else if table.short_flags.contains(c) {
                out.short.push((c, None));
            }
        }
    }
    Some(out)
}

/// `find` starting points (`.` when none) and the paths of its file-naming predicates, unless an
/// excluded action, list or link option is used; options and predicates are whole words.
fn find(args: &[String]) -> Option<Vec<String>> {
    const EXCLUDED: [&str; 12] = [
        "-delete",
        "-exec",
        "-execdir",
        "-ok",
        "-okdir",
        "-fprint",
        "-fprint0",
        "-fprintf",
        "-fls",
        "-files0-from",
        "-L",
        "-follow",
    ];
    const PATH_VALUED: [&str; 4] = ["-newer", "-anewer", "-cnewer", "-samefile"];
    if args.iter().any(|a| EXCLUDED.contains(&a.as_str())) {
        return None;
    }
    // Leading options of find itself (-H, -P, -D…, -O…) precede the starting points.
    let start = args
        .iter()
        .position(|a| {
            !matches!(a.as_str(), "-H" | "-P") && !a.starts_with("-D") && !a.starts_with("-O")
        })
        .unwrap_or(args.len());
    let mut points: Vec<String> = args[start..]
        .iter()
        .take_while(|a| !a.starts_with('-') && *a != "(" && *a != "!")
        .cloned()
        .collect();
    if points.is_empty() {
        points.push(".".to_owned());
    }
    for (i, arg) in args.iter().enumerate() {
        // `-newerXY` names a file unless `Y` is `t` (a time string).
        let newer_xy = arg
            .strip_prefix("-newer")
            .is_some_and(|xy| xy.len() == 2 && !xy.ends_with('t'));
        if PATH_VALUED.contains(&arg.as_str()) || newer_xy {
            points.push(args.get(i + 1)?.clone());
        }
    }
    Some(points)
}

/// The path operands of `test` and `[` (§5 table): the word after each file test, and the words
/// before and after `-ef`, `-nt` and `-ot`, unless that word is itself one of these operators;
/// `None` for `-v` and `-R`. Operators are whole words.
fn test_operands(args: &[String]) -> Option<Vec<String>> {
    const FILE_TESTS: [&str; 20] = [
        "-a", "-b", "-c", "-d", "-e", "-f", "-g", "-h", "-k", "-p", "-r", "-s", "-u", "-w", "-x",
        "-G", "-L", "-N", "-O", "-S",
    ];
    const BINARY: [&str; 3] = ["-ef", "-nt", "-ot"];
    let words: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|w| *w != "]")
        .collect();
    if words.iter().any(|w| *w == "-v" || *w == "-R") {
        return None;
    }
    let operator = |w: &str| FILE_TESTS.contains(&w) || BINARY.contains(&w);
    let mut paths = Vec::new();
    for (i, w) in words.iter().enumerate() {
        if operator(w)
            && let Some(next) = words.get(i + 1).filter(|n| !operator(n))
        {
            paths.push((*next).to_owned());
        }
        if BINARY.contains(w)
            && let Some(prev) = i
                .checked_sub(1)
                .and_then(|p| words.get(p))
                .filter(|p| !operator(p))
        {
            paths.push((*prev).to_owned());
        }
    }
    Some(paths)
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
    const GLOBAL_EXCLUDED: [&str; 7] = [
        "-c",
        "--config-env",
        "--exec-path",
        "--git-dir",
        "--work-tree",
        "--namespace",
        // `--bare` makes the current directory the repository (D-035).
        "--bare",
    ];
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
    // The implicit operand `.` when there is no `-C` (§5 "Implicit operand"; D-026).
    if paths.is_empty() {
        paths.push(".".to_owned());
    }
    let (subcommand, rest) = (args[index].as_str(), &args[index + 1..]);
    // Excluded options in every spelling (`--open=…`, `-iOvi`) and the options whose value is a
    // path operand (D-026, D-029).
    let (short_paths, long_paths): (&str, &[&str]) = match subcommand {
        "blame" => ("S", &["contents", "ignore-revs-file"]),
        "grep" => ("f", &[]),
        "ls-files" => ("X", &["exclude-from"]),
        "config" => ("f", &["file"]),
        "rev-parse" => ("", &["resolve-git-dir"]),
        _ => ("", &[]),
    };
    let scanned = scan(
        rest,
        &Table {
            short_paths,
            long_paths,
            short_excluded: "O",
            long_excluded: &["output", "ext-diff", "open-files-in-pager"],
            others: &["exclude"],
            ..Table::NONE
        },
    )?;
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
    paths.extend(scanned.paths.iter().cloned());
    paths.extend(scanned.operands.into_iter().skip(usize::from(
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

#[cfg(test)]
mod tests {
    #![allow(clippy::panic)] // test code (C001-T-018)

    use super::read_only_operands;
    use crate::permission::bash::{Analysis, analyse};

    fn operands(command: &str) -> Option<Vec<String>> {
        let Analysis::Parsed(subs) = analyse(command) else {
            panic!("{command} parses");
        };
        read_only_operands(&subs[0])
    }

    /// C001-IF-011 §5 table, third and fourth columns, in every spelling (defects D-026, D-029):
    /// the path operands of a read-only form, `None` for an excluded one.
    #[test]
    fn table_options_in_every_spelling() {
        let some = |paths: &[&str]| Some(paths.iter().map(|p| (*p).to_owned()).collect());
        let rows: Vec<(&str, Option<Vec<String>>)> = vec![
            // Third column: values that are path operands.
            ("date -f dates.txt", some(&["dates.txt"])),
            ("date --file=dates.txt", some(&["dates.txt"])),
            ("date -r ref.txt", some(&["ref.txt"])),
            ("diff --from-file=a.txt b.txt", some(&["a.txt", "b.txt"])),
            ("diff --from a.txt b.txt", some(&["a.txt", "b.txt"])),
            ("file -m magic.txt x", some(&["magic.txt", "x"])),
            ("du -X ex.txt", some(&["ex.txt", "."])),
            ("du --exclude=build", some(&["."])),
            ("realpath --relative-to=base x", some(&["base", "x"])),
            ("tree --gitfile=g", some(&["g", "."])),
            ("tree --info", some(&["."])),
            ("sort --random-source=r in.txt", some(&["r", "in.txt"])),
            ("grep -f p.txt src", some(&["p.txt", "src"])),
            ("grep -fp.txt src", some(&["p.txt", "src"])),
            ("grep --exclude-from=x key src", some(&["x", "src"])),
            ("grep --exclude=x key src", some(&["src"])),
            ("grep -r key", some(&["."])),
            ("grep -d recurse key", some(&["."])),
            ("grep key", some(&[])),
            ("rg --ignore-file=i pat src", some(&["i", "src"])),
            ("rg --ignore pat src", some(&["src"])),
            ("rg pat", some(&["."])),
            ("rg --files src", some(&["src"])),
            ("rg --files", some(&["."])),
            ("find src -newer ref", some(&["src", "ref"])),
            ("find src -newermt yesterday", some(&["src"])),
            ("find src -newerma ref", some(&["src", "ref"])),
            ("ls", some(&["."])),
            ("test -f a.txt", some(&["a.txt"])),
            ("[ a -nt b ]", some(&["b", "a"])),
            ("git log", some(&["."])),
            ("git -C docs log", some(&["docs"])),
            ("git blame --contents=c f", some(&[".", "c", "f"])),
            ("git ls-files -X ex", some(&[".", "ex"])),
            ("git config -f cfg --list", some(&[".", "cfg"])),
            // Fourth column: excluded whatever the value.
            ("wc --files0-from=list", None),
            ("wc --files0=list", None),
            ("file -f list", None),
            ("file -C -m magic.txt", None),
            ("du -L", None),
            ("du --dereference", None),
            ("tree -R", None),
            ("tree -l", None),
            ("tree -o out", None),
            ("ls -RL", None),
            ("ls --dereference --recursive", None),
            ("diff -r a b", None),
            ("sort -T /tmp in.txt", None),
            ("sort -uo out in.txt", None),
            ("sort -uoout in.txt", None),
            ("sort --compress=sh in.txt", None),
            ("sort --files0-from=- ", None),
            ("grep -R key src", None),
            ("grep -iR key src", None),
            ("rg -L pat", None),
            ("rg --hostname-bin=x pat", None),
            ("find -L src", None),
            ("find src -files0-from list", None),
            ("test -v X", None),
            ("git --bare log", None),
            ("git grep -iOvi x", None),
            ("git grep --open='sh -c id' x", None),
            ("git log --output=x", None),
        ];
        for (command, expected) in rows {
            assert_eq!(operands(command), expected, "{command}");
        }
        // `diff -r` with `--no-dereference` is read-only.
        assert!(operands("diff -r --no-dereference a b").is_some());
    }
}
