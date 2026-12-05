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
    /// Whether it is a process substitution word `<( … )` or `>( … )`: a pipe, no path operand
    /// (C001-IF-011 §5 "Literal words"; defect D-025).
    pub substitution: bool,
}

/// One subcommand found at any nesting depth (C001-REQ-0727, C001-REQ-0728): a simple command
/// or an evaluating construct (C001-IF-011 §4.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubCommand {
    /// Leading assignments, then the command name and its arguments; redirections excluded. Empty
    /// for an evaluating construct.
    pub words: Vec<Word>,
    /// The source text of the simple command; for an evaluating construct its matching text
    /// (C001-IF-011 §4.4 "Matching text of an evaluating construct").
    pub text: String,
    /// Redirections as (operator, target as written), for C001-IF-011 §4.6: those of the simple
    /// command, or of the compound command or function body the construct or command belongs
    /// to.
    pub redirects: Vec<(String, String)>,
    /// What the subcommand is.
    pub kind: Kind,
    /// Whether it stands in a loop body or a function body, which can run it more than once or
    /// before the subcommands that precede it (§5 "Directory changes", defect D-026).
    pub in_body: bool,
}

/// The kind of a subcommand (C001-IF-011 §4.2; defect D-027).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A simple command.
    Simple,
    /// A simple command that evaluates a word (§4.2 "Evaluating subcommands"): an allow rule
    /// approves it only by equality with its matching text.
    Evaluating,
    /// An evaluating construct (§4.2 "Evaluating constructs"), no simple command: its text is its
    /// matching text, matched by equality for allow rules and as a pattern for deny and ask rules.
    Construct,
    /// The redirections of a compound command or function body (§4.6, defect D-028): no
    /// subcommand for any rule, only file accesses.
    Redirections,
    /// The file-test operands of a `[[ … ]]` that is no evaluating construct, as its words (§5
    /// "File tests of `[[ … ]]`", defect D-026): no subcommand for any rule; the read-only set
    /// approves no subcommand of the command unless each is literal and inside.
    FileTests,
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

    /// Whether a bare `xargs` is among the wrappers stripped from this subcommand: it then runs
    /// with arguments that `xargs` reads from standard input, which the analysis does not see, so
    /// it is never read-only and the operands of a `tee` so run cannot be resolved (C001-IF-011
    /// §4.3 "`xargs`"; defect D-026).
    #[must_use]
    pub fn runs_under_xargs(&self) -> bool {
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
                return false;
            }
            if rest[0].text == "xargs" {
                return true;
            }
            rest = &rest[skip..];
        }
    }

    /// The matching text of §4.4 for `purpose`: the words that [`SubCommand::stripped`] leaves,
    /// each as written, joined by one space; no redirection is part of it, wherever it stands
    /// (defect D-019). For [`Purpose::Approval`] and a subcommand that keeps its leading
    /// assignments, its whole text, assignments and wrappers included (§4.3 item 1; defect
    /// D-013). An evaluating construct has its own text for every purpose. For
    /// [`Purpose::Restriction`] a subcommand of assignments or redirections only has the empty
    /// text (§4.4 "Empty matching text", defect D-030); for [`Purpose::Approval`] a simple command
    /// of redirections only has none: it is no subcommand for allow rules (critic CR-82).
    #[must_use]
    pub fn matching_text(&self, purpose: Purpose) -> Option<String> {
        match self.kind {
            Kind::Construct => return Some(self.text.clone()),
            Kind::Redirections | Kind::FileTests => return None,
            Kind::Simple | Kind::Evaluating => {}
        }
        if purpose == Purpose::Approval && self.keeps_assignments() {
            return self.exact_text();
        }
        let words = self.stripped(purpose)?;
        if purpose == Purpose::Approval && words.is_empty() {
            return None;
        }
        Some(join(words.iter().map(|w| w.text.as_str())))
    }

    /// The unquoted matching text of §4.4 "Texts for deny and ask rules" (defect D-036): the
    /// words' values (quotes and escapes removed as the shell removes them, expansions kept as
    /// written), leading assignments, wrappers and `exec` and `env` with their options removed.
    /// `None` for an evaluating construct and for the redirections of a compound command.
    #[must_use]
    pub fn unquoted_text(&self) -> Option<String> {
        if !matches!(self.kind, Kind::Simple | Kind::Evaluating) {
            return None;
        }
        let values: Vec<String> = self
            .words
            .iter()
            .skip_while(|w| w.assignment)
            .map(|w| unquoted(&w.text))
            .collect();
        let mut rest: Vec<&str> = values.iter().map(String::as_str).collect();
        loop {
            let skip = match wrapper_len_texts(&rest) {
                0 => exec_env_len(&rest),
                n => n,
            };
            if skip == 0 || skip >= rest.len() {
                break;
            }
            rest.drain(..skip);
        }
        Some(join(rest.into_iter()))
    }

    /// The texts that deny and ask rules are matched against: the matching text, then the
    /// unquoted matching text when it differs (C001-IF-011 §4.4; defect D-036).
    #[must_use]
    pub fn restriction_texts(&self) -> Vec<String> {
        let mut texts: Vec<String> = self
            .matching_text(Purpose::Restriction)
            .into_iter()
            .collect();
        if let Some(unquoted) = self.unquoted_text()
            && !texts.contains(&unquoted)
        {
            texts.push(unquoted);
        }
        texts
    }

    /// Whether an allow rule approves the subcommand only by equality with its matching text:
    /// it keeps its leading assignments, or it is an evaluating subcommand or construct (§4.2,
    /// §4.3 item 1; defects D-013, D-027).
    #[must_use]
    pub fn exact_only(&self) -> bool {
        matches!(self.kind, Kind::Evaluating | Kind::Construct) || self.keeps_assignments()
    }

    /// Whether the simple command is a form of C001-IF-011 §5 item 2 or §4.2 "Evaluating
    /// subcommands" items 2 and 3, decided on its words after §4.3 (defects D-023, D-027):
    /// `printf` with an option, `%n`, or a numeric conversion with an argument that is no number
    /// word; `test` or `[` with `-v`, `-R` or an arithmetic operator beside a word that is no number
    /// word; a word `{name}` followed directly by a redirection operator; `let`; a builtin that
    /// takes a variable name with a word whose value holds a `[` followed later by `$` or a
    /// backquote.
    #[must_use]
    pub fn evaluating_form(&self) -> bool {
        // A named file descriptor: `{name}` whose text is followed directly by `<` or `>`.
        let named_fd = self.words.iter().any(|w| {
            is_brace_name(&w.text)
                && self
                    .text
                    .get(w.start + w.text.len()..)
                    .is_some_and(|rest| rest.starts_with(['<', '>']))
        });
        if named_fd {
            return true;
        }
        let Some(words) = self.stripped(Purpose::Restriction) else {
            return false;
        };
        let values: Vec<String> = words.iter().map(|w| unquoted(&w.text)).collect();
        let Some((name, args)) = values.split_first() else {
            return false;
        };
        let number = |i: usize| words.get(i + 1).is_some_and(|w| is_number_word(&w.text));
        match name.as_str() {
            "printf" => printf_evaluates(words),
            "test" | "[" => args.iter().enumerate().any(|(i, a)| {
                matches!(a.as_str(), "-v" | "-R")
                    || (matches!(a.as_str(), "-eq" | "-ne" | "-lt" | "-le" | "-gt" | "-ge")
                        && !(i > 0 && number(i - 1) && number(i + 1)))
            }),
            "let" => true,
            "read" | "unset" | "declare" | "typeset" | "local" | "export" | "readonly"
            | "mapfile" | "readarray" | "getopts" | "wait" | "vared" => {
                args.iter().any(|v| holds_subscript(v))
            }
            "print" => {
                let print_v = args
                    .iter()
                    .take_while(|a| a.starts_with('-') && a.as_str() != "--")
                    .any(|a| a.chars().skip(1).all(|c| c.is_ascii_alphabetic()) && a.contains('v'));
                print_v && args.iter().any(|v| holds_subscript(v))
            }
            _ => false,
        }
    }

    /// Whether allow rules and the read-only set must approve it (§4.2): not a simple command of
    /// redirections only (critic CR-82), not the redirections of a compound command.
    #[must_use]
    pub fn needs_approval(&self) -> bool {
        match self.kind {
            Kind::Construct | Kind::Evaluating => true,
            Kind::Redirections | Kind::FileTests => false,
            Kind::Simple => !self.words.is_empty(),
        }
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
    wrapper_len_texts(&texts)
}

/// The options a command accepts, for [`option_words`].
pub(crate) struct OptionSpec<'a> {
    /// One-letter options without a value.
    pub short_flags: &'a str,
    /// One-letter options with a value, attached (`-k5`) or in the next word (`-k 5`).
    pub short_valued: &'a str,
    /// Long options without a value.
    pub long_flags: &'a [&'a str],
    /// Long options with a value, after `=` or in the next word.
    pub long_valued: &'a [&'a str],
    /// `-N` with digits is an option (`nice -5`).
    pub numeric: bool,
}

/// One option word, as [`option_words`] reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum OptionWord {
    /// A one-letter option, with its value if it takes one.
    Short(char, Option<String>),
    /// A long option by its full name, with its value if it takes one.
    Long(String, Option<String>),
    /// `-N`.
    Numeric,
}

/// The options at the start of `args` in every spelling (C001-IF-011 §4.3 "Spellings of wrapper
/// options", §5 "Spellings of options"; defect D-029): grouped one-letter options, a value
/// attached to its one-letter option or in the next word, a long option with `=value` or the
/// value in the next word, and a unique prefix of a long option. Returns the options read and the
/// number of words they take, `--` included; `None` when a word that starts with `-` is no option
/// of `spec`, or an option lacks its value.
pub(crate) fn option_words(
    args: &[&str],
    spec: &OptionSpec<'_>,
) -> Option<(Vec<OptionWord>, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        if *arg == "--" {
            return Some((out, i + 1));
        }
        if let Some(long) = arg.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((n, v)) => (n, Some(v.to_owned())),
                None => (long, None),
            };
            let full = long_name(name, spec)?;
            if spec.long_valued.contains(&full) {
                let value = match value {
                    Some(v) => v,
                    None => {
                        i += 1;
                        (*args.get(i)?).to_owned()
                    }
                };
                out.push(OptionWord::Long(full.to_owned(), Some(value)));
            } else if value.is_some() {
                return None;
            } else {
                out.push(OptionWord::Long(full.to_owned(), None));
            }
            i += 1;
            continue;
        }
        let Some(group) = arg.strip_prefix('-').filter(|g| !g.is_empty()) else {
            break;
        };
        if spec.numeric && group.bytes().all(|b| b.is_ascii_digit()) {
            out.push(OptionWord::Numeric);
            i += 1;
            continue;
        }
        for (at, c) in group.char_indices() {
            if spec.short_flags.contains(c) {
                out.push(OptionWord::Short(c, None));
            } else if spec.short_valued.contains(c) {
                let rest = &group[at + c.len_utf8()..];
                let value = if rest.is_empty() {
                    i += 1;
                    (*args.get(i)?).to_owned()
                } else {
                    rest.to_owned()
                };
                out.push(OptionWord::Short(c, Some(value)));
                break;
            } else {
                return None;
            }
        }
        i += 1;
    }
    Some((out, i))
}

/// The long option that `name` names exactly or as a unique prefix.
fn long_name<'a>(name: &str, spec: &OptionSpec<'a>) -> Option<&'a str> {
    let all = spec.long_flags.iter().chain(spec.long_valued);
    if let Some(exact) = all.clone().find(|l| **l == name) {
        return Some(exact);
    }
    let mut matches = all.filter(|l| !name.is_empty() && l.starts_with(name));
    let first = matches.next()?;
    matches.next().is_none().then_some(*first)
}

/// [`wrapper_len`] on word texts (or values, for the unquoted matching text): the wrapper and its
/// options in every spelling (§4.3 item 2; defect D-029), 0 when the first word is no wrapper or a
/// word that starts with `-` is no option of it (the wrapper is then kept).
fn wrapper_len_texts(texts: &[&str]) -> usize {
    let Some((name, args)) = texts.split_first() else {
        return 0;
    };
    let with = |spec: OptionSpec<'_>| option_words(args, &spec).map_or(0, |(_, n)| 1 + n);
    let none = OptionSpec {
        short_flags: "",
        short_valued: "",
        long_flags: &[],
        long_valued: &[],
        numeric: false,
    };
    match *name {
        "timeout" => {
            let Some((_, n)) = option_words(
                args,
                &OptionSpec {
                    short_flags: "v",
                    short_valued: "sk",
                    long_flags: &["preserve-status", "foreground", "verbose"],
                    long_valued: &["signal", "kill-after"],
                    ..none
                },
            ) else {
                return 0;
            };
            // Then its duration.
            if args.get(n).is_some_and(|d| !d.starts_with('-')) {
                n + 2
            } else {
                0
            }
        }
        "time" => with(OptionSpec {
            short_flags: "p",
            ..none
        }),
        "nice" => with(OptionSpec {
            short_valued: "n",
            long_valued: &["adjustment"],
            numeric: true,
            ..none
        }),
        "nohup" | "builtin" | "noglob" => 1,
        "stdbuf" => with(OptionSpec {
            short_valued: "ioe",
            long_valued: &["input", "output", "error"],
            ..none
        }),
        // `command -v NAME` and `command -V NAME` are lookups, not wrappers.
        "command" if args.first().is_some_and(|a| *a == "-v" || *a == "-V") => 0,
        "command" => with(OptionSpec {
            short_flags: "p",
            ..none
        }),
        // A bare `xargs` only: any option keeps it.
        "xargs" if args.first().is_some_and(|a| a.starts_with('-')) => 0,
        "xargs" => 1,
        _ => 0,
    }
}

/// The number of leading values that form `exec` or `env` with their options (and `env`'s
/// assignments), for deny and ask rules only (C001-IF-011 §4.4 "Texts for deny and ask rules";
/// defect D-036); 0 when the first value is neither, when an option is not listed (`env -S`), or
/// when no command name follows.
fn exec_env_len(values: &[&str]) -> usize {
    let Some((name, args)) = values.split_first() else {
        return 0;
    };
    // (one-letter flags, one-letter options with a value, long flags, long options with a value)
    let (flags, valued, long_flags, long_valued): (&str, &str, &[&str], &[&str]) = match *name {
        "exec" => ("cl", "a", &[], &[]),
        "env" => (
            "i0v",
            "uCPa",
            &[
                "--ignore-environment",
                "--null",
                "--debug",
                "--list-signal-handling",
                "--default-signal",
                "--ignore-signal",
                "--block-signal",
            ],
            &["--unset", "--chdir", "--argv0"],
        ),
        _ => return 0,
    };
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        if *arg == "--" {
            i += 1;
            break;
        }
        if *arg == "-" && *name == "env" {
            i += 1;
            continue;
        }
        if let Some(long) = arg.strip_prefix("--") {
            let (key, has_value) = match long.split_once('=') {
                Some((k, _)) => (format!("--{k}"), true),
                None => (format!("--{long}"), false),
            };
            if long_flags.contains(&key.as_str()) {
                i += 1;
            } else if long_valued.contains(&key.as_str()) {
                i += if has_value { 1 } else { 2 };
            } else {
                return 0;
            }
            continue;
        }
        let Some(group) = arg.strip_prefix('-').filter(|g| !g.is_empty()) else {
            break;
        };
        let mut consumed = 1;
        for (index, letter) in group.char_indices() {
            if flags.contains(letter) {
                continue;
            }
            if valued.contains(letter) {
                // The value is the rest of the word, or the next word.
                if index + letter.len_utf8() == group.len() {
                    consumed = 2;
                }
                break;
            }
            return 0;
        }
        i += consumed;
    }
    if *name == "env" {
        while args.get(i).is_some_and(|a| a.contains('=')) {
            i += 1;
        }
    }
    // Only when a command name follows.
    if i < args.len() { 1 + i } else { 0 }
}

/// The value of a word: quotes and escapes removed as the shell removes them (`"rm"`, `'rm'`,
/// `r\m` and `$'\x72m'` give `rm`); expansions are kept as written (C001-IF-011 §4.4).
#[must_use]
pub fn unquoted(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut chars = word.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                for q in chars.by_ref() {
                    if q == '\'' {
                        break;
                    }
                    out.push(q);
                }
            }
            '"' => {
                while let Some(q) = chars.next() {
                    match q {
                        '"' => break,
                        '\\' => match chars.peek() {
                            Some(&n @ ('$' | '`' | '"' | '\\' | '\n')) => {
                                chars.next();
                                if n != '\n' {
                                    out.push(n);
                                }
                            }
                            _ => out.push('\\'),
                        },
                        _ => out.push(q),
                    }
                }
            }
            '\\' => {
                if let Some(n) = chars.next()
                    && n != '\n'
                {
                    out.push(n);
                }
            }
            '$' if chars.peek() == Some(&'\'') => {
                chars.next();
                ansi_c(&mut chars, &mut out);
            }
            '$' if chars.peek() == Some(&'"') => {}
            _ => out.push(c),
        }
    }
    out
}

/// The body of a `$'…'` string up to its closing `'`, with its escapes resolved.
fn ansi_c(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, out: &mut String) {
    while let Some(c) = chars.next() {
        match c {
            '\'' => return,
            '\\' => {
                let Some(e) = chars.next() else { return };
                let simple = match e {
                    'n' => Some('\n'),
                    't' => Some('\t'),
                    'r' => Some('\r'),
                    'a' => Some('\u{7}'),
                    'b' => Some('\u{8}'),
                    'e' | 'E' => Some('\u{1b}'),
                    'f' => Some('\u{c}'),
                    'v' => Some('\u{b}'),
                    '\\' | '\'' | '"' | '?' => Some(e),
                    _ => None,
                };
                if let Some(s) = simple {
                    out.push(s);
                    continue;
                }
                let (radix, max, mut digits) = match e {
                    'x' => (16, 2, String::new()),
                    'u' => (16, 4, String::new()),
                    'U' => (16, 8, String::new()),
                    '0'..='7' => (8, 2, e.to_string()),
                    other => {
                        out.push('\\');
                        out.push(other);
                        continue;
                    }
                };
                while digits.len() < max + usize::from(radix == 8)
                    && chars.peek().is_some_and(|d| d.is_digit(radix))
                {
                    digits.extend(chars.next());
                }
                match u32::from_str_radix(&digits, radix)
                    .ok()
                    .and_then(char::from_u32)
                {
                    Some(ch) if !digits.is_empty() => out.push(ch),
                    _ => {
                        out.push('\\');
                        out.push(e);
                    }
                }
            }
            _ => out.push(c),
        }
    }
}

/// Whether the text after an unquoted `{` closes it with an unquoted `,` or `..` before the
/// closing `}`.
fn brace_expansion(after: &str) -> bool {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut prev = '\0';
    for c in after.chars() {
        if escaped {
            escaped = false;
            prev = c;
            continue;
        }
        match (quote, c) {
            (None, '\\') => escaped = true,
            (None, '\'' | '"') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, '}') => return false,
            (None, ',') => return true,
            (None, '.') if prev == '.' => return true,
            _ => {}
        }
        prev = c;
    }
    false
}

/// `texts` joined by one space.
fn join<'a>(texts: impl Iterator<Item = &'a str>) -> String {
    texts.collect::<Vec<_>>().join(" ")
}

/// Whether `text` is `{name}` with a shell variable name.
pub(crate) fn is_brace_name(text: &str) -> bool {
    text.strip_prefix('{')
        .and_then(|t| t.strip_suffix('}'))
        .is_some_and(is_name)
}

/// Whether a value holds a `[` followed later by `$` or a backquote (§4.2 "Evaluating
/// subcommands" item 3).
fn holds_subscript(value: &str) -> bool {
    value
        .find('[')
        .is_some_and(|i| value[i..].contains('$') || value[i..].contains('`'))
}

/// A number word: a literal word whose value is an optional sign, ASCII digits, and optionally a
/// `.` and more digits (C001-IF-011 §5 item 1).
#[must_use]
pub fn is_number_word(text: &str) -> bool {
    let Some(value) = literal(text) else {
        return false;
    };
    let digits = value.strip_prefix(['+', '-']).unwrap_or(&value);
    let (whole, fraction) = match digits.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (digits, None),
    };
    !whole.is_empty()
        && whole.bytes().all(|b| b.is_ascii_digit())
        && fraction.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether the `printf` words (name first) evaluate a word (§5 item 2): an option before the
/// format, `%n` in the format, or a numeric conversion (or a `*` width or precision) with an
/// argument that is no number word.
fn printf_evaluates(words: &[Word]) -> bool {
    let mut rest = &words[1..];
    if let Some(first) = rest.first() {
        let value = unquoted(&first.text);
        if value == "--" {
            rest = &rest[1..];
        } else if value.starts_with('-') && value.len() > 1 {
            return true;
        }
    }
    let Some((format, args)) = rest.split_first() else {
        return false;
    };
    let format = unquoted(&format.text);
    if format.contains("%n") {
        return true;
    }
    let mut numeric = false;
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            continue;
        }
        let mut spec = String::new();
        while let Some(&n) = chars.peek() {
            chars.next();
            if n.is_ascii_alphabetic() || n == '%' {
                spec.push(n);
                break;
            }
            spec.push(n);
        }
        let conversion = spec.chars().last().unwrap_or('%');
        if spec.contains('*') || !matches!(conversion, 's' | 'b' | 'q' | 'c' | '%') {
            numeric = true;
        }
    }
    numeric && args.iter().any(|a| !is_number_word(&a.text))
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
    // zsh replaces `=name` by the path of the command `name` (defect D-025).
    if word.starts_with('=') {
        return None;
    }
    let mut out = String::with_capacity(word.len());
    let mut chars = word.chars();
    let mut quote: Option<char> = None;
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (Some('\''), _) => out.push(c),
            // An unquoted `(`: an extended glob or a zsh glob qualifier (defect D-025).
            (Some(_), '$' | '`') | (None, '$' | '`' | '*' | '?' | '(') => return None,
            // A brace expansion: `{…}` holding an unquoted `,` or `..` (defect D-025).
            (None, '{') if brace_expansion(chars.as_str()) => return None,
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

/// A Bash path word (a path operand, a redirection target or a `tee` operand) as the path the
/// caller resolves, classified on the word as written (C001-IF-011 §8 "`~` in Bash words"; defect
/// D-022):
///
/// - an unquoted leading `~` followed by an unquoted `/` or by nothing gives `~` or `~/rest`,
///   quotes removed: the caller puts the session's `HOME` in place of the `~`;
/// - a leading `~` the shell leaves as written (quoted or escaped) gives the literal prefixed with
///   `./`, so that no returned path starting with `~` stands for anything but `HOME`;
/// - `None` when the word is not literal ([`literal`]) or cannot be resolved: an unquoted leading
///   `~` followed by any other character (`~u/x`, `~+`, `~"/x"`), or a word that starts with a
///   variable name and `=` holding an unquoted `~` right after that `=` or after an unquoted `:`.
#[must_use]
pub fn path_literal(word: &str) -> Option<String> {
    let value = literal(word)?;
    if let Some(rest) = word.strip_prefix('~') {
        return (rest.is_empty() || rest.starts_with('/')).then_some(value);
    }
    if assignment_tilde(word) {
        return None;
    }
    Some(if value.starts_with('~') {
        format!("./{value}")
    } else {
        value
    })
}

/// Whether `word` starts with a variable name and `=` and holds an unquoted `~` right after that
/// `=` or after an unquoted `:`, which bash expands outside POSIX mode.
fn assignment_tilde(word: &str) -> bool {
    let Some((name, value)) = word.split_once('=') else {
        return false;
    };
    if !is_name(name) {
        return false;
    }
    let mut quote: Option<char> = None;
    let mut after_separator = true;
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (None, '~') if after_separator => return true,
            (Some(q), c) if c == q => quote = None,
            (Some('"'), '\\') | (None, '\\') => {
                chars.next();
            }
            (None, '\'' | '"') => quote = Some(c),
            _ => {}
        }
        after_separator = quote.is_none() && c == ':';
    }
    false
}

/// Whether `text` is a shell variable name.
fn is_name(text: &str) -> bool {
    let mut chars = text.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::{path_literal, wrapper_len_texts};

    /// C001-IF-011 §4.3 "Spellings of wrapper options" (defect D-029): the words each wrapper
    /// spelling takes before the command; 0 keeps the wrapper.
    #[test]
    fn every_wrapper_spelling_is_stripped() {
        let rows: [(&str, usize); 26] = [
            ("timeout 5 rm", 2),
            ("timeout -s KILL 5 rm", 4),
            ("timeout -sKILL 5 rm", 3),
            ("timeout --signal KILL 5 rm", 4),
            ("timeout --signal=KILL 5 rm", 3),
            ("timeout --sig=KILL 5 rm", 3),
            ("timeout -k 5 5 rm", 4),
            ("timeout -k5 5 rm", 3),
            ("timeout --kill-after=5 5 rm", 3),
            ("timeout -vk 5 5 rm", 4),
            ("timeout --preserve-status --foreground 5 rm", 4),
            ("timeout -z 5 rm", 0),
            ("timeout -k", 0),
            ("time -p rm", 2),
            ("nice rm", 1),
            ("nice -n 5 rm", 3),
            ("nice -n5 rm", 2),
            ("nice -5 rm", 2),
            ("nice --adjustment 5 rm", 3),
            ("nice --adjustment=5 rm", 2),
            ("nice -x rm", 0),
            ("stdbuf -o L rm", 3),
            ("stdbuf -oL -eL rm", 3),
            ("stdbuf --output=L rm", 2),
            ("xargs rm", 1),
            ("xargs -0 rm", 0),
        ];
        for (command, expected) in rows {
            let texts: Vec<&str> = command.split(' ').collect();
            assert_eq!(wrapper_len_texts(&texts), expected, "{command}");
        }
    }

    /// C001-IF-011 §8 "`~` in Bash words" item 2 (defect D-022): the classification of a word
    /// as written.
    #[test]
    fn tilde_words_are_classified_as_written() {
        let rows: [(&str, Option<&str>); 17] = [
            // `HOME` stands for the `~`.
            ("~", Some("~")),
            ("~/x", Some("~/x")),
            ("~/\"my file\"", Some("~/my file")),
            // Not resolvable.
            ("~u/x", None),
            ("~+/x", None),
            ("~-", None),
            ("~1", None),
            ("~\"/x\"", None),
            ("a=~/x", None),
            ("P=/opt:~/x", None),
            // Ordinary characters.
            ("'~/x'", Some("./~/x")),
            ("\"~/x\"", Some("./~/x")),
            (r"\~/x", Some("./~/x")),
            ("notes.txt~", Some("notes.txt~")),
            ("a='~/x'", Some("a=~/x")),
            ("P=/opt:'~'/x", Some("P=/opt:~/x")),
            ("1a=~/x", Some("1a=~/x")),
        ];
        for (word, expected) in rows {
            assert_eq!(path_literal(word).as_deref(), expected, "{word}");
        }
    }
}
