//! The nesting bound of the Bash analysis (C001-IF-011 §4.1 "Nesting bound"; C001-NFR-009,
//! C001-REQ-0729; defect D-031).
//!
//! A scan of the command text before any parse counts the levels of subshells, groups, compound
//! commands, function bodies, `[[ … ]]` and parenthesised expressions, and of the texts that the
//! analysis parses again (command, backquote and process substitutions, parameter expansions,
//! arithmetic), over the whole text: a substitution starts at the level where it stands, quoted
//! or not. Quoted text, comments and here-document bodies hold no level, apart from the
//! substitutions in an unquoted body. An `if` counts once up to its `fi`; a closer that does not
//! match the innermost opener lowers nothing (a `case` pattern's `)`). A `case` counts
//! [`CASE_LEVELS`] levels up to its `esac`, because the parser's time grows exponentially with
//! nested `case` commands (defect D-040). The scan may count more levels than the shell sees,
//! never fewer: an over-count only makes a command unparseable.

/// The bound: a command that nests more levels in all is unparseable without being parsed.
pub const MAX_LEVELS: usize = 64;

/// The levels one `case` command counts (C001-IF-011 §4.1; defect D-040, Q-casenesting-01): at
/// most 8 nested `case` commands fit in [`MAX_LEVELS`].
pub const CASE_LEVELS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Open {
    /// `(`: a subshell, a process substitution, a `[[ ( … ) ]]` or arithmetic parenthesis.
    Paren,
    /// `{ …; }`.
    Brace,
    /// `[[ … ]]`.
    Test,
    /// `if … fi`.
    If,
    /// `for`, `select`, `while`, `until` … `done`.
    Loop,
    /// `case … esac`.
    Case,
    /// `$( … )`.
    CommandSub,
    /// `` ` … ` ``.
    Backquote,
    /// `${ … }`.
    Param,
    /// `(( … ))` and `$(( … ))`.
    Arith,
    /// `" … "`: no level.
    Quote,
}

/// Whether `text` nests more than `bound` levels, starting at `base` (C001-IF-011 §4.1).
#[must_use]
pub fn too_deep(text: &str, base: usize, bound: usize) -> bool {
    Scan::new(base, bound).run(text)
}

struct Scan {
    stack: Vec<Open>,
    base: usize,
    bound: usize,
    /// At a word that starts a command (a keyword counts there only).
    command: bool,
    /// Pending here-documents of the current line: (delimiter, unquoted).
    pending: Vec<(String, bool)>,
}

impl Scan {
    fn new(base: usize, bound: usize) -> Self {
        Self {
            stack: Vec::new(),
            base,
            bound,
            command: true,
            pending: Vec::new(),
        }
    }

    /// The levels open: a quote holds none, a `case` counts [`CASE_LEVELS`] (defect D-040),
    /// every other kind one.
    fn level(&self) -> usize {
        self.base
            + self
                .stack
                .iter()
                .map(|o| match o {
                    Open::Quote => 0,
                    Open::Case => CASE_LEVELS,
                    _ => 1,
                })
                .sum::<usize>()
    }

    fn top(&self) -> Option<Open> {
        self.stack.last().copied()
    }

    /// Pushes `open`; `true` when the bound is passed.
    fn push(&mut self, open: Open) -> bool {
        self.stack.push(open);
        self.level() > self.bound
    }

    fn pop_if(&mut self, open: Open) {
        if self.top() == Some(open) {
            self.stack.pop();
        }
    }

    /// `true` when the text nests too deep.
    fn run(mut self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            let next = chars.get(i + 1).copied();
            match self.top() {
                Some(Open::Quote | Open::Param) => {
                    let in_quote = self.top() == Some(Open::Quote);
                    match c {
                        '"' if in_quote => {
                            self.stack.pop();
                        }
                        '"' => {
                            if self.push(Open::Quote) {
                                return true;
                            }
                        }
                        '}' if !in_quote => {
                            self.stack.pop();
                        }
                        '\'' if !in_quote => i = skip_single(&chars, i),
                        '\\' => i += 1,
                        '`' => {
                            if self.push(Open::Backquote) {
                                return true;
                            }
                            self.command = true;
                        }
                        '$' if self.dollar(&chars, &mut i) == Some(true) => return true,
                        _ => {}
                    }
                }
                Some(Open::Arith) => match c {
                    '(' => {
                        if self.push(Open::Paren) {
                            return true;
                        }
                    }
                    ')' if next == Some(')') => {
                        self.stack.pop();
                        i += 1;
                    }
                    '\\' => i += 1,
                    '\'' => i = skip_single(&chars, i),
                    '"' | '`' | '$' if self.code(&chars, &mut i) => return true,
                    _ => {}
                },
                Some(Open::Paren) if self.inside_arith() => match c {
                    '(' => {
                        if self.push(Open::Paren) {
                            return true;
                        }
                    }
                    ')' => {
                        self.stack.pop();
                    }
                    '\\' => i += 1,
                    '\'' => i = skip_single(&chars, i),
                    '"' | '`' | '$' if self.code(&chars, &mut i) => return true,
                    _ => {}
                },
                _ => {
                    if self.code(&chars, &mut i) {
                        return true;
                    }
                }
            }
            i += 1;
        }
        false
    }

    /// Whether the innermost non-parenthesis opener is arithmetic.
    fn inside_arith(&self) -> bool {
        self.stack
            .iter()
            .rev()
            .find(|o| **o != Open::Paren)
            .is_some_and(|o| *o == Open::Arith)
    }

    /// `$` at `chars[*i]`: a substitution or expansion opener. `Some(true)` when the bound is
    /// passed, `Some(false)` when one was opened, `None` for a plain `$`.
    fn dollar(&mut self, chars: &[char], i: &mut usize) -> Option<bool> {
        match (chars.get(*i + 1), chars.get(*i + 2)) {
            (Some('('), Some('(')) => {
                *i += 2;
                Some(self.push(Open::CommandSub) || self.push(Open::Arith))
            }
            (Some('('), _) => {
                *i += 1;
                self.command = true;
                Some(self.push(Open::CommandSub))
            }
            (Some('{'), _) => {
                *i += 1;
                Some(self.push(Open::Param))
            }
            _ => None,
        }
    }

    /// One character of command text at `chars[*i]`; `true` when the bound is passed.
    #[allow(clippy::too_many_lines)] // one match over the command-text characters
    fn code(&mut self, chars: &[char], i: &mut usize) -> bool {
        let c = chars[*i];
        match c {
            '\n' => {
                self.command = true;
                if !self.pending.is_empty() {
                    return self.bodies(chars, i);
                }
            }
            ' ' | '\t' | '\r' => {}
            '#' if *i == 0 || chars[*i - 1].is_whitespace() || ";&|(".contains(chars[*i - 1]) => {
                while *i + 1 < chars.len() && chars[*i + 1] != '\n' {
                    *i += 1;
                }
            }
            '\'' => {
                *i = skip_single(chars, *i);
                self.command = false;
            }
            '"' => {
                self.command = false;
                return self.push(Open::Quote);
            }
            '\\' => {
                *i += 1;
                self.command = false;
            }
            '`' => {
                if self.top() == Some(Open::Backquote) {
                    self.stack.pop();
                    self.command = false;
                } else {
                    self.command = true;
                    return self.push(Open::Backquote);
                }
            }
            '$' => {
                self.command = false;
                return self.dollar(chars, i).unwrap_or(false);
            }
            '(' => {
                if self.command && chars.get(*i + 1) == Some(&'(') {
                    *i += 1;
                    self.command = false;
                    return self.push(Open::Arith);
                }
                self.command = true;
                return self.push(Open::Paren);
            }
            ')' => {
                // A `case` pattern's `)` closes no level.
                if let Some(Open::Paren | Open::CommandSub) = self.top() {
                    self.stack.pop();
                }
                self.command = true;
            }
            ';' | '&' | '|' => self.command = true,
            '<' | '>' => {
                if chars.get(*i + 1) == Some(&'(') {
                    *i += 1;
                    self.command = true;
                    return self.push(Open::Paren);
                }
                if c == '<' && chars.get(*i + 1) == Some(&'<') && chars.get(*i + 2) != Some(&'<') {
                    self.here_document(chars, i);
                }
            }
            '{' if chars.get(*i + 1).is_some_and(|n| n.is_whitespace()) && self.command => {
                return self.push(Open::Brace);
            }
            '}' if self.command => self.pop_if(Open::Brace),
            _ => return self.word(chars, i),
        }
        false
    }

    /// A word at `chars[*i]`: a keyword at a command's start opens or closes a level.
    fn word(&mut self, chars: &[char], i: &mut usize) -> bool {
        let start = *i;
        let mut end = start;
        while end < chars.len()
            && !chars[end].is_whitespace()
            && !";&|()<>'\"`\\$".contains(chars[end])
        {
            end += 1;
        }
        let word: String = chars[start..end].iter().collect();
        *i = end.saturating_sub(1).max(start);
        let at_command = self.command;
        self.command = false;
        if word == "]]" {
            self.pop_if(Open::Test);
            return false;
        }
        if !at_command {
            return false;
        }
        match word.as_str() {
            "if" => {
                self.command = true;
                return self.push(Open::If);
            }
            "fi" => self.pop_if(Open::If),
            "case" => return self.push(Open::Case),
            "esac" => self.pop_if(Open::Case),
            "for" | "select" | "while" | "until" => {
                self.command = matches!(word.as_str(), "while" | "until");
                return self.push(Open::Loop);
            }
            "done" => self.pop_if(Open::Loop),
            "[[" => return self.push(Open::Test),
            "then" | "do" | "else" | "elif" | "!" | "time" | "coproc" => self.command = true,
            _ => {}
        }
        false
    }

    /// `<<` or `<<-` at `chars[*i]`: records the delimiter of a here-document.
    fn here_document(&mut self, chars: &[char], i: &mut usize) {
        let mut j = *i + 2;
        if chars.get(j) == Some(&'-') {
            j += 1;
        }
        while chars.get(j).is_some_and(|c| *c == ' ' || *c == '\t') {
            j += 1;
        }
        let mut delimiter = String::new();
        let mut quoted = false;
        while let Some(&c) = chars.get(j) {
            if c.is_whitespace() || ";&|()<>".contains(c) {
                break;
            }
            match c {
                '\'' | '"' | '\\' => quoted = true,
                _ => delimiter.push(c),
            }
            j += 1;
        }
        *i = j.saturating_sub(1);
        self.pending.push((delimiter, !quoted));
    }

    /// The bodies of the pending here-documents after the line feed at `chars[*i]`: skipped, an
    /// unquoted body's substitutions counted from the current level.
    fn bodies(&mut self, chars: &[char], i: &mut usize) -> bool {
        let pending = std::mem::take(&mut self.pending);
        for (delimiter, unquoted) in pending {
            let mut body = String::new();
            loop {
                let start = *i + 1;
                if start >= chars.len() {
                    *i = chars.len();
                    break;
                }
                let end = chars[start..]
                    .iter()
                    .position(|c| *c == '\n')
                    .map_or(chars.len(), |p| start + p);
                let line: String = chars[start..end].iter().collect();
                *i = end;
                if line.trim_start_matches('\t') == delimiter {
                    break;
                }
                body.push_str(&line);
                body.push('\n');
            }
            if unquoted
                && too_deep(
                    &format!("\"{}\"", body.replace('"', "_")),
                    self.level(),
                    self.bound,
                )
            {
                return true;
            }
        }
        false
    }
}

/// The index of the closing `'` of the single-quoted text that opens at `chars[i]`.
fn skip_single(chars: &[char], i: usize) -> usize {
    chars[i + 1..]
        .iter()
        .position(|c| *c == '\'')
        .map_or(chars.len(), |p| i + 1 + p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn levels(text: &str) -> usize {
        (0..=200)
            .find(|b| !too_deep(text, 0, *b))
            .unwrap_or(usize::MAX)
    }

    #[test]
    fn each_kind_counts_one_level() {
        assert_eq!(levels("echo hi"), 0);
        assert_eq!(levels("( echo hi )"), 1);
        assert_eq!(levels("{ echo hi; }"), 1);
        assert_eq!(levels("if true; then echo hi; fi"), 1);
        assert_eq!(levels("if a; then b; elif c; then d; else e; fi"), 1);
        assert_eq!(levels("while false; do echo hi; done"), 1);
        assert_eq!(levels("f() { echo hi; }"), 1);
        assert_eq!(levels("echo $(echo hi)"), 1);
        assert_eq!(levels("echo `echo hi`"), 1);
        assert_eq!(levels("echo ${x:-y}"), 1);
        assert_eq!(levels("[[ -n x ]]"), 1);
        assert_eq!(levels("[[ ( -n x ) ]]"), 2);
        assert_eq!(levels("( ( echo hi ) )"), 2);
        assert_eq!(
            levels("( case x in a) ( case x in a) echo;; esac );; esac )"),
            18
        );
        // Defect D-040: 8 nested `case` commands fit in the bound, 9 do not.
        let cases = |n: usize| {
            format!(
                "{}echo hi{}",
                "case x in a) ".repeat(n),
                ";; esac".repeat(n)
            )
        };
        assert_eq!(levels(&cases(8)), 64);
        let pairs = |n: usize| {
            format!(
                "{}echo hi{}",
                "( case x in a) ".repeat(n),
                " ;; esac )".repeat(n)
            )
        };
        assert_eq!(levels(&pairs(1)), 9, "one pair");
        assert_eq!(levels(&pairs(7)), 63, "seven pairs");
        assert!(!too_deep(&cases(8), 0, MAX_LEVELS));
        assert!(too_deep(&cases(9), 0, MAX_LEVELS));
    }

    #[test]
    fn quoted_text_comments_and_bodies_hold_no_level() {
        assert_eq!(levels("echo '((((((((('"), 0);
        assert_eq!(levels("echo \"((((((((\""), 0);
        assert_eq!(levels("echo hi # ( ( ( ("), 0);
        assert_eq!(levels("cat <<'EOF'\n$( ( ( ( x ) ) ) )\nEOF"), 0);
        assert_eq!(levels("cat <<EOF\n( ( ( (\nEOF"), 0);
        // An unquoted body's substitutions count.
        assert_eq!(levels("cat <<EOF\n$( ( x ) )\nEOF"), 2);
        // Substitutions in double quotes count.
        assert_eq!(levels("echo \"$( ( x ) )\""), 2);
    }

    #[test]
    fn arithmetic_is_no_here_document() {
        assert_eq!(levels("(( 1 << 2 ))\n( ( echo hi ) )"), 2);
        assert_eq!(levels("echo $(( (1 + 2) * 3 ))"), 3);
    }

    #[test]
    fn levels_add_up_over_substitutions() {
        let inner = format!("{}echo hi{}", "( ".repeat(40), " )".repeat(40));
        let spread = format!("{}echo $({inner}){}", "( ".repeat(40), " )".repeat(40));
        assert_eq!(levels(&spread), 81);
        assert!(too_deep(&spread, 0, MAX_LEVELS));
        let at_bound = format!("{}echo hi{}", "( ".repeat(64), " )".repeat(64));
        assert!(!too_deep(&at_bound, 0, MAX_LEVELS));
        let past = format!("{}echo hi{}", "( ".repeat(65), " )".repeat(65));
        assert!(too_deep(&past, 0, MAX_LEVELS));
    }
}
