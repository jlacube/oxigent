//! The engine's own Bash command model (C001-IF-011 §4.2 to §4.5): no parser type appears here.

/// One word of a simple command, as written, with its byte span in the subcommand's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    /// The word as written: quotes and escapes kept.
    pub text: String,
    /// Byte offset of its first character in [`SubCommand::text`].
    pub start: usize,
    /// Whether it is a leading variable assignment (`NAME=value` before the command name).
    pub assignment: bool,
}

/// One simple command found at any nesting depth (C001-REQ-0727, C001-REQ-0728).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubCommand {
    /// Leading assignments, then the command name and its arguments; redirections excluded.
    pub words: Vec<Word>,
    /// The source text of the simple command.
    pub text: String,
    /// Redirections as (operator, target as written), for C001-IF-011 §4.6.
    pub redirects: Vec<(String, String)>,
}

/// The result of analysing a command text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Analysis {
    /// Every simple command, in the order found.
    Parsed(Vec<SubCommand>),
    /// The text does not parse (C001-REQ-0729).
    Unparseable,
}

/// The variables an allow rule tolerates in front of a command (C001-IF-011 §4.5).
pub const SAFE_VARIABLES: [&str; 23] = [
    "LANG",
    "LANGUAGE",
    "LC_ALL",
    "LC_COLLATE",
    "LC_CTYPE",
    "LC_MESSAGES",
    "LC_MONETARY",
    "LC_NUMERIC",
    "LC_TIME",
    "TZ",
    "TERM",
    "COLUMNS",
    "LINES",
    "NO_COLOR",
    "FORCE_COLOR",
    "CLICOLOR",
    "CLICOLOR_FORCE",
    "RUST_BACKTRACE",
    "RUST_LOG",
    "NODE_ENV",
    "PYTHONUNBUFFERED",
    "PYTHONDONTWRITEBYTECODE",
    "CI",
];

/// Why the words of a subcommand were stripped (C001-IF-011 §4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// For deny and ask rules: every leading assignment is removed.
    Restriction,
    /// For allow rules and the read-only set: only safe literal assignments are removed.
    Approval,
}

impl SubCommand {
    /// Whether the subcommand keeps its leading assignments for allow rules and the read-only set
    /// (C001-IF-011 §4.3 item 1; C001-REQ-0732, defect D-013): it has one that does not assign a
    /// §4.5 name a literal value, or it is made of assignments only.
    #[must_use]
    pub fn keeps_assignments(&self) -> bool {
        let leading = self.words.iter().take_while(|w| w.assignment);
        let mut count = 0;
        for word in leading {
            if !is_safe_assignment(&word.text) {
                return true;
            }
            count += 1;
        }
        count > 0 && count == self.words.len()
    }

    /// The words left after §4.3 for `purpose`: leading assignments, then leading wrappers,
    /// removed. `None` for [`Purpose::Approval`] when the subcommand keeps its leading assignments
    /// ([`SubCommand::keeps_assignments`]): it is not read-only, and it matches an allow rule only
    /// by its whole text ([`SubCommand::matching_text`]).
    #[must_use]
    pub fn stripped(&self, purpose: Purpose) -> Option<&[Word]> {
        if purpose == Purpose::Approval && self.keeps_assignments() {
            return None;
        }
        let mut rest = self.words.as_slice();
        while let Some((first, tail)) = rest.split_first() {
            if !first.assignment {
                break;
            }
            rest = tail;
        }
        loop {
            let skip = wrapper_len(rest);
            if skip == 0 || skip >= rest.len() {
                return Some(rest);
            }
            rest = &rest[skip..];
        }
    }

    /// The matching text of §4.4 for `purpose`: the source text from the first word left by
    /// [`SubCommand::stripped`], trimmed, with every run of unquoted white space reduced to one
    /// space. For [`Purpose::Approval`] and a subcommand that keeps its leading assignments, its
    /// whole text: every word as written (assignments and wrappers included), joined by one
    /// space, without redirections; allow rules match it by equality only (§4.3 item 1, §4.4;
    /// defect D-013). `None` when no word is left.
    #[must_use]
    pub fn matching_text(&self, purpose: Purpose) -> Option<String> {
        if purpose == Purpose::Approval && self.keeps_assignments() {
            return self.exact_text();
        }
        let first = self.stripped(purpose)?.first()?;
        let tail = self.text.get(first.start..).unwrap_or_default();
        Some(collapse(tail))
    }

    /// The whole text of a subcommand that keeps its leading assignments: its words as written,
    /// joined by one space (C001-IF-011 §4.3 item 1, §11 "Shared code"). `None` for any other
    /// subcommand, or one without words.
    #[must_use]
    pub fn exact_text(&self) -> Option<String> {
        (self.keeps_assignments() && !self.words.is_empty()).then(|| {
            self.words
                .iter()
                .map(|w| w.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
    }
}

/// Whether `word` (as written) assigns a §4.5 variable a literal value.
fn is_safe_assignment(word: &str) -> bool {
    let Some((name, value)) = word.split_once('=') else {
        return false;
    };
    SAFE_VARIABLES.contains(&name)
        && !value.contains('$')
        && !value.contains('`')
        && !value.contains("<(")
        && !value.contains(">(")
}

/// The number of leading words that form one wrapper of §4.3 item 2 (C001-REQ-0730), 0 when
/// the first word is not a wrapper.
fn wrapper_len(words: &[Word]) -> usize {
    let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    let Some((name, args)) = texts.split_first() else {
        return 0;
    };
    let options = |takes_value: &[&str], flags: &[&str], long_valued: &[&str]| -> usize {
        let mut i = 0;
        while let Some(arg) = args.get(i) {
            if takes_value.contains(arg) {
                i += 2;
            } else if flags.contains(arg) || long_valued.iter().any(|l| arg.starts_with(l)) {
                i += 1;
            } else {
                break;
            }
        }
        i
    };
    match *name {
        "timeout" => {
            let n = options(
                &["-s", "-k"],
                &["--preserve-status", "--foreground", "-v"],
                &["--signal=", "--kill-after="],
            );
            // Then its duration.
            if args.get(n).is_some_and(|d| !d.starts_with('-')) {
                n + 2
            } else {
                0
            }
        }
        "time" => 1 + options(&[], &["-p"], &[]),
        "nice" => {
            let mut i = 0;
            while let Some(arg) = args.get(i) {
                if *arg == "-n" {
                    i += 2;
                } else if arg.starts_with("--adjustment=")
                    || arg
                        .strip_prefix('-')
                        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                {
                    i += 1;
                } else {
                    break;
                }
            }
            1 + i
        }
        "nohup" | "builtin" | "noglob" => 1,
        "stdbuf" => {
            let mut i = 0;
            while let Some(arg) = args.get(i) {
                if ["-i", "-o", "-e"].contains(arg) {
                    i += 2;
                } else if ["-i", "-o", "-e", "--input=", "--output=", "--error="]
                    .iter()
                    .any(|p| arg.starts_with(p) && arg.len() > p.len())
                {
                    i += 1;
                } else {
                    break;
                }
            }
            1 + i
        }
        "command" => {
            // `command -v NAME` and `command -V NAME` are lookups, not wrappers.
            if args.first().is_some_and(|a| *a == "-v" || *a == "-V") {
                0
            } else {
                1 + options(&[], &["-p"], &[])
            }
        }
        "xargs" => {
            if args.first().is_some_and(|a| a.starts_with('-')) {
                0
            } else {
                1
            }
        }
        _ => 0,
    }
}

/// `text` trimmed, with every run of unquoted white space reduced to one space; quotes and
/// escapes are kept as written. Tolerates an unterminated quote.
#[must_use]
pub fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut pending_space = false;
    for c in text.trim().chars() {
        if escaped {
            out.push(c);
            escaped = false;
            continue;
        }
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                } else if c == '\\' && q == '"' {
                    escaped = true;
                }
                out.push(c);
            }
            None if c.is_whitespace() => pending_space = true,
            None => {
                if pending_space {
                    out.push(' ');
                    pending_space = false;
                }
                if c == '\'' || c == '"' {
                    quote = Some(c);
                } else if c == '\\' {
                    escaped = true;
                }
                out.push(c);
            }
        }
    }
    out
}

/// The literal value of a word as written: quotes removed and escapes resolved. `None` when the
/// word holds an unquoted or double-quoted expansion (`$`, backquote) or an unquoted glob
/// character (`*`, `?`, `[`), whose value cannot be known before the command runs. A leading
/// `~` is kept as written; the caller maps it to the home directory.
#[must_use]
pub fn literal(word: &str) -> Option<String> {
    let mut out = String::with_capacity(word.len());
    let mut chars = word.chars();
    let mut quote: Option<char> = None;
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (Some('\''), _) => out.push(c),
            (Some(_), '$' | '`') | (None, '$' | '`' | '*' | '?') => return None,
            // `[` opens a bracket expression only when a `]` follows (`[ -f a ]` is literal).
            (None, '[') if chars.as_str().contains(']') => return None,
            (Some(_), '\\') => match chars.next() {
                Some(next @ ('$' | '`' | '"' | '\\')) => out.push(next),
                Some(next) => {
                    out.push('\\');
                    out.push(next);
                }
                None => return None,
            },
            (None, '\\') => out.push(chars.next()?),
            (None, '\'' | '"') => quote = Some(c),
            _ => out.push(c),
        }
    }
    quote.is_none().then_some(out)
}
