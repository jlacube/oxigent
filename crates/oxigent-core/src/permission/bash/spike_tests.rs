//! C001-T-004 spike: `brush-parser` in bash mode on every C001-IF-011 §4.1 construct.
//!
//! Each case parses a command and lists every simple command at any depth (C001-IF-011 §4.2),
//! with its words as written, its source text from the parser's byte spans (§4.4) and its
//! redirections (§4.6). The walker is test code; C001-T-039 builds the adapter from it and keeps
//! these cases as its regression suite. Scenario IDs name the acceptance scenarios a case mirrors.

use brush_parser::ast::{
    self, Command, CommandPrefixOrSuffixItem, CompoundCommand, CompoundList, IoFileRedirectKind,
    IoFileRedirectTarget, IoRedirect, SourceLocation,
};
use brush_parser::word::{self, WordPiece, WordPieceWithSource};
use brush_parser::{Parser, ParserOptions};

/// One simple command found by the walk.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SubCommand {
    /// Assignments and words as written (redirections excluded).
    words: Vec<String>,
    /// Source text of the simple command, cut from the input by the parser's byte span.
    text: String,
    /// Redirections as (operator, target as written).
    redirects: Vec<(String, String)>,
}

/// Bash mode: not POSIX mode, not sh mode (C001-ADR-002; docs/dependencies.md).
fn bash_options() -> ParserOptions {
    ParserOptions {
        posix_mode: false,
        sh_mode: false,
        ..ParserOptions::default()
    }
}

fn parse(src: &str) -> Result<ast::Program, String> {
    let options = bash_options();
    let mut parser = Parser::new(std::io::BufReader::new(src.as_bytes()), &options);
    parser.parse_program().map_err(|e| e.to_string())
}

/// Every simple command of `src` at any depth, in source order of discovery.
fn subcommands(src: &str) -> Result<Vec<SubCommand>, String> {
    let program = parse(src)?;
    let mut walker = Walker {
        src,
        out: Vec::new(),
    };
    for complete in &program.complete_commands {
        walker.compound_list(complete)?;
    }
    Ok(walker.out)
}

fn words_of(src: &str) -> Vec<Vec<String>> {
    match subcommands(src) {
        Ok(cmds) => cmds.into_iter().map(|c| c.words).collect(),
        Err(e) => panic!("{src:?} did not parse: {e}"),
    }
}

fn owned(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|r| r.iter().map(|s| (*s).to_owned()).collect())
        .collect()
}

struct Walker<'a> {
    src: &'a str,
    out: Vec<SubCommand>,
}

impl Walker<'_> {
    fn compound_list(&mut self, list: &CompoundList) -> Result<(), String> {
        for item in &list.0 {
            let and_or = &item.0;
            self.pipeline(&and_or.first)?;
            for next in &and_or.additional {
                match next {
                    ast::AndOr::And(p) | ast::AndOr::Or(p) => self.pipeline(p)?,
                }
            }
        }
        Ok(())
    }

    fn pipeline(&mut self, pipeline: &ast::Pipeline) -> Result<(), String> {
        for command in &pipeline.seq {
            self.command(command)?;
        }
        Ok(())
    }

    fn command(&mut self, command: &Command) -> Result<(), String> {
        match command {
            Command::Simple(simple) => self.simple(simple),
            Command::Compound(compound, redirects) => {
                self.compound(compound)?;
                if let Some(list) = redirects {
                    for r in &list.0 {
                        self.redirect_nested(r)?;
                    }
                }
                Ok(())
            }
            Command::Function(def) => self.compound(&def.body.0),
        }
    }

    fn compound(&mut self, compound: &CompoundCommand) -> Result<(), String> {
        match compound {
            CompoundCommand::BraceGroup(g) => self.compound_list(&g.list),
            CompoundCommand::Subshell(s) => self.compound_list(&s.list),
            CompoundCommand::ForClause(f) => {
                for w in f.values.iter().flatten() {
                    self.word_nested(&w.value)?;
                }
                self.compound_list(&f.body.list)
            }
            CompoundCommand::ArithmeticForClause(f) => self.compound_list(&f.body.list),
            CompoundCommand::CaseClause(c) => {
                self.word_nested(&c.value.value)?;
                for item in &c.cases {
                    if let Some(cmd) = &item.cmd {
                        self.compound_list(cmd)?;
                    }
                }
                Ok(())
            }
            CompoundCommand::IfClause(i) => {
                self.compound_list(&i.condition)?;
                self.compound_list(&i.then)?;
                for e in i.elses.iter().flatten() {
                    if let Some(cond) = &e.condition {
                        self.compound_list(cond)?;
                    }
                    self.compound_list(&e.body)?;
                }
                Ok(())
            }
            CompoundCommand::WhileClause(w) | CompoundCommand::UntilClause(w) => {
                self.compound_list(&w.0)?;
                self.compound_list(&w.1.list)
            }
            CompoundCommand::Coprocess(c) => self.command(&c.body),
            // `(( ))` and `[[ ]]` contain no simple command, but their operands may hold
            // command substitutions, which run.
            CompoundCommand::Arithmetic(a) => self.word_nested(&format!("\"{}\"", a.expr.value)),
            CompoundCommand::ExtendedTest(t) => self.test_expr(&t.expr),
        }
    }

    fn test_expr(&mut self, expr: &ast::ExtendedTestExpr) -> Result<(), String> {
        match expr {
            ast::ExtendedTestExpr::And(a, b) | ast::ExtendedTestExpr::Or(a, b) => {
                self.test_expr(a)?;
                self.test_expr(b)
            }
            ast::ExtendedTestExpr::Not(e) | ast::ExtendedTestExpr::Parenthesized(e) => {
                self.test_expr(e)
            }
            ast::ExtendedTestExpr::UnaryTest(_, w) => self.word_nested(&w.value),
            ast::ExtendedTestExpr::BinaryTest(_, a, b) => {
                self.word_nested(&a.value)?;
                self.word_nested(&b.value)
            }
        }
    }

    fn simple(&mut self, simple: &ast::SimpleCommand) -> Result<(), String> {
        let text = simple
            .location()
            .and_then(|span| self.src.get(span.start.byte_offset..span.end.byte_offset))
            .unwrap_or_default()
            .to_owned();
        let mut words = Vec::new();
        let mut redirects = Vec::new();
        let mut nested: Vec<String> = Vec::new();
        for item in simple.prefix.iter().flat_map(|p| p.0.iter()) {
            self.item(item, &mut words, &mut redirects, &mut nested);
        }
        if let Some(w) = &simple.word_or_name {
            words.push(w.value.clone());
            nested.push(w.value.clone());
        }
        for item in simple.suffix.iter().flat_map(|s| s.0.iter()) {
            self.item(item, &mut words, &mut redirects, &mut nested);
        }
        self.out.push(SubCommand {
            words,
            text,
            redirects,
        });
        for w in nested {
            self.word_nested(&w)?;
        }
        Ok(())
    }

    fn item(
        &mut self,
        item: &CommandPrefixOrSuffixItem,
        words: &mut Vec<String>,
        redirects: &mut Vec<(String, String)>,
        nested: &mut Vec<String>,
    ) {
        match item {
            CommandPrefixOrSuffixItem::Word(w) => {
                words.push(w.value.clone());
                nested.push(w.value.clone());
            }
            CommandPrefixOrSuffixItem::AssignmentWord(_, w) => {
                words.push(w.value.clone());
                nested.push(w.value.clone());
            }
            CommandPrefixOrSuffixItem::IoRedirect(r) => {
                redirects.push(describe_redirect(r));
                if let Some(text) = redirect_nested_text(r) {
                    nested.push(text);
                }
                if let IoRedirect::File(_, _, IoFileRedirectTarget::ProcessSubstitution(_, s)) = r {
                    nested.push(format!("$({})", s.list));
                }
            }
            CommandPrefixOrSuffixItem::ProcessSubstitution(kind, s) => {
                let op = match kind {
                    ast::ProcessSubstitutionKind::Read => "<",
                    ast::ProcessSubstitutionKind::Write => ">",
                };
                words.push(format!("{op}({})", s.list));
                nested.push(format!("$({})", s.list));
            }
        }
    }

    fn redirect_nested(&mut self, r: &IoRedirect) -> Result<(), String> {
        if let Some(text) = redirect_nested_text(r) {
            self.word_nested(&text)?;
        }
        Ok(())
    }

    /// Parses a word's pieces and walks every command substitution in it.
    fn word_nested(&mut self, text: &str) -> Result<(), String> {
        let pieces = word::parse(text, &bash_options()).map_err(|e| e.to_string())?;
        self.pieces(&pieces)
    }

    fn pieces(&mut self, pieces: &[WordPieceWithSource]) -> Result<(), String> {
        for p in pieces {
            match &p.piece {
                WordPiece::CommandSubstitution(inner)
                | WordPiece::BackquotedCommandSubstitution(inner) => {
                    let found = subcommands(inner)?;
                    self.out.extend(found);
                }
                WordPiece::DoubleQuotedSequence(seq)
                | WordPiece::GettextDoubleQuotedSequence(seq) => self.pieces(seq)?,
                _ => {}
            }
        }
        Ok(())
    }
}

/// The text of a redirection that may hold a command substitution: a file target, a here
/// string, or the body of a here-document with an unquoted delimiter.
fn redirect_nested_text(r: &IoRedirect) -> Option<String> {
    match r {
        IoRedirect::File(_, _, IoFileRedirectTarget::Filename(w)) => Some(w.value.clone()),
        IoRedirect::HereString(_, w) | IoRedirect::OutputAndError(w, _) => Some(w.value.clone()),
        IoRedirect::HereDocument(_, doc) if doc.requires_expansion => {
            // Substitutions in an unquoted here-document body run; wrap the body so the word
            // parser treats it as double-quoted text.
            Some(format!("\"{}\"", doc.doc.value.replace('"', "\\\"")))
        }
        _ => None,
    }
}

fn describe_redirect(r: &IoRedirect) -> (String, String) {
    match r {
        IoRedirect::File(fd, kind, target) => {
            let fd = fd.map(|n| n.to_string()).unwrap_or_default();
            let op = match kind {
                IoFileRedirectKind::Read => "<",
                IoFileRedirectKind::Write => ">",
                IoFileRedirectKind::Append => ">>",
                IoFileRedirectKind::ReadAndWrite => "<>",
                IoFileRedirectKind::Clobber => ">|",
                IoFileRedirectKind::DuplicateInput => "<&",
                IoFileRedirectKind::DuplicateOutput => ">&",
            };
            let target = match target {
                IoFileRedirectTarget::Filename(w) | IoFileRedirectTarget::Duplicate(w) => {
                    w.value.clone()
                }
                IoFileRedirectTarget::Fd(n) => n.to_string(),
                IoFileRedirectTarget::ProcessSubstitution(_, s) => format!("({})", s.list),
            };
            (format!("{fd}{op}"), target)
        }
        IoRedirect::HereDocument(_, doc) => ("<<".to_owned(), doc.here_end.value.clone()),
        IoRedirect::HereString(_, w) => ("<<<".to_owned(), w.value.clone()),
        IoRedirect::OutputAndError(w, append) => (
            if *append { "&>>" } else { "&>" }.to_owned(),
            w.value.clone(),
        ),
    }
}

// ---- §4.1 lists and pipelines (C001-TS-0736, C001-TS-0737) ----

#[test]
fn spike_lists_and_pipelines_ts_0736() {
    let expected = owned(&[&["make", "release"], &["curl", "https://example.com/"]]);
    for sep in [" && ", " || ", "; ", " | ", " |& ", " & ", "\n"] {
        let src = format!("make release{sep}curl https://example.com/");
        assert_eq!(words_of(&src), expected, "separator {sep:?}");
    }
}

#[test]
fn spike_allowed_and_read_only_ts_0737() {
    assert_eq!(
        words_of("make release && ls dist"),
        owned(&[&["make", "release"], &["ls", "dist"]])
    );
}

#[test]
fn spike_pipe_and_adds_stderr_duplication() {
    // `|&` is parsed as `|` plus `2>&1` on the left command.
    let cmds = subcommands("make |& tee log").expect("parses");
    assert_eq!(cmds[0].words, ["make"]);
    assert_eq!(cmds[0].redirects, [("2>&".to_owned(), "1".to_owned())]);
    assert_eq!(cmds[1].words, ["tee", "log"]);
}

// ---- §4.2 nested subcommands (C001-TS-0738) ----

#[test]
fn spike_nested_deny_targets_ts_0738() {
    let cases: [(&str, &[&[&str]]); 5] = [
        (
            "echo ok; rm -rf build",
            &[&["echo", "ok"], &["rm", "-rf", "build"]],
        ),
        (
            "(cd /work/proj && rm -rf build)",
            &[&["cd", "/work/proj"], &["rm", "-rf", "build"]],
        ),
        (
            "echo $(rm -rf build)",
            &[&["echo", "$(rm -rf build)"], &["rm", "-rf", "build"]],
        ),
        (
            "echo `rm -rf build`",
            &[&["echo", "`rm -rf build`"], &["rm", "-rf", "build"]],
        ),
        (
            "for d in build; do rm -rf $d; done",
            &[&["rm", "-rf", "$d"]],
        ),
    ];
    for (src, expected) in cases {
        assert_eq!(words_of(src), owned(expected), "{src}");
    }
}

#[test]
fn spike_group_and_subshell() {
    assert_eq!(
        words_of("{ echo a; rm b; } && (ls; pwd)"),
        owned(&[&["echo", "a"], &["rm", "b"], &["ls"], &["pwd"]])
    );
}

#[test]
fn spike_substitution_inside_double_quotes() {
    assert_eq!(
        words_of("echo \"x $(rm -rf y) z\""),
        owned(&[&["echo", "\"x $(rm -rf y) z\""], &["rm", "-rf", "y"]])
    );
    assert_eq!(
        words_of("echo \"$(echo \"$(rm deep)\")\""),
        owned(&[
            &["echo", "\"$(echo \"$(rm deep)\")\""],
            &["echo", "\"$(rm deep)\""],
            &["rm", "deep"],
        ])
    );
}

#[test]
fn spike_backquotes_inside_double_quotes() {
    assert_eq!(
        words_of("echo \"`rm q`\""),
        owned(&[&["echo", "\"`rm q`\""], &["rm", "q"]])
    );
}

#[test]
fn spike_here_documents() {
    // Unquoted delimiter: the body is expanded, so its substitution runs.
    let unquoted = words_of("cat <<EOF\nline $(rm a)\nEOF\n");
    assert_eq!(unquoted, owned(&[&["cat"], &["rm", "a"]]));
    // Quoted delimiter: the body is literal text.
    assert_eq!(
        words_of("cat <<'EOF'\nline $(rm a)\nEOF\n"),
        owned(&[&["cat"]])
    );
    assert_eq!(
        words_of("cat <<\"EOF\"\nline $(rm a)\nEOF\n"),
        owned(&[&["cat"]])
    );
    // `<<-` strips leading tabs and is still a here-document.
    assert_eq!(words_of("cat <<-EOF\n\tx\n\tEOF\n"), owned(&[&["cat"]]));
}

#[test]
fn spike_case_patterns() {
    assert_eq!(
        words_of("case $x in a) rm a;; b|c) echo b;; *) ls;; esac"),
        owned(&[&["rm", "a"], &["echo", "b"], &["ls"]])
    );
}

#[test]
fn spike_extended_test_and_arithmetic() {
    assert_eq!(
        words_of("[[ -f x && $y == z ]] && echo yes"),
        owned(&[&["echo", "yes"]])
    );
    assert_eq!(
        words_of("(( n > 1 )) || echo small"),
        owned(&[&["echo", "small"]])
    );
}

#[test]
fn spike_process_substitution() {
    let cmds = words_of("diff <(ls a) <(ls b) && tee >(rm c) < in");
    assert!(cmds.contains(&owned(&[&["ls", "a"]])[0]), "{cmds:?}");
    assert!(cmds.contains(&owned(&[&["ls", "b"]])[0]), "{cmds:?}");
    assert!(cmds.contains(&owned(&[&["rm", "c"]])[0]), "{cmds:?}");
    assert_eq!(cmds[0][0], "diff");
}

#[test]
fn spike_redirections_of_ifc_011_4_6() {
    let cases: [(&str, &str, &str); 9] = [
        ("cat < in", "<", "in"),
        ("echo x > out", ">", "out"),
        ("echo x >> out", ">>", "out"),
        ("echo x >| out", ">|", "out"),
        ("cmd &> out", "&>", "out"),
        ("cmd &>> out", "&>>", "out"),
        ("cmd 2> err", "2>", "err"),
        ("cmd 3>> log", "3>>", "log"),
        ("cmd <> both", "<>", "both"),
    ];
    for (src, op, target) in cases {
        let cmds = subcommands(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert_eq!(cmds.len(), 1, "{src}");
        assert!(
            cmds[0]
                .redirects
                .contains(&(op.to_owned(), target.to_owned())),
            "{src}: {:?}",
            cmds[0].redirects
        );
        assert!(
            !cmds[0].words.iter().any(|w| w == target),
            "{src}: target not a word"
        );
    }
    // A file-descriptor duplication is a redirection, not a file operand.
    let dup = subcommands("cmd 2>&1").expect("parses");
    assert_eq!(dup[0].redirects, [("2>&".to_owned(), "1".to_owned())]);
}

#[test]
fn spike_leading_assignments() {
    assert_eq!(
        words_of("LANG=C BAR=$(rm x) make arg"),
        owned(&[&["LANG=C", "BAR=$(rm x)", "make", "arg"], &["rm", "x"]])
    );
}

#[test]
fn spike_if_while_until_function() {
    assert_eq!(
        words_of("if a; then b; elif c; then d; else e; fi"),
        owned(&[&["a"], &["b"], &["c"], &["d"], &["e"]])
    );
    assert_eq!(words_of("while a; do b; done"), owned(&[&["a"], &["b"]]));
    assert_eq!(words_of("until a; do b; done"), owned(&[&["a"], &["b"]]));
    assert_eq!(words_of("f() { rm x; }; f"), owned(&[&["rm", "x"], &["f"]]));
}

// ---- §4.1 unparseable commands (C001-TS-0739, C001-REQ-0729) ----

#[test]
fn spike_unparseable_ts_0739() {
    for src in [
        "make release &&",
        "echo \"x; rm -rf ~",
        "rm -rf build &&",
        "cat <<EOF\nno end\n",
        "echo 'open",
        "(ls",
        "echo $(ls",
    ] {
        assert!(subcommands(src).is_err(), "{src:?} must not parse");
    }
}

// ---- §4.4 source positions ----

#[test]
fn spike_source_spans_give_matching_text() {
    let cmds = subcommands("FOO=1   git  'log  x'   && ls").expect("parses");
    assert_eq!(cmds[0].text, "FOO=1   git  'log  x'");
    assert_eq!(cmds[1].text, "ls");
    // Multi-byte text: spans are byte offsets.
    let utf8 = subcommands("echo é && ls").expect("parses");
    assert_eq!(utf8[0].text, "echo é");
}
