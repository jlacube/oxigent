//! The Bash-analysis adapter (C001-ADR-002; C001-COMP-005 adapter rule): the only module that
//! names `brush-parser` types. It parses in bash mode and maps the tree to the command model.
//!
//! Every simple command at any depth is listed (C001-IF-011 §4.2): inside lists, pipelines,
//! groups, subshells, loops, `if` and `case` bodies, function bodies, and inside command and
//! process substitutions, which are found by parsing each word with `brush_parser::word::parse`
//! and each substitution body again with the program parser, as the C001-T-004 spike walker did.

use brush_parser::ast::{
    self, Command, CommandPrefixOrSuffixItem, CompoundCommand, CompoundList, IoFileRedirectKind,
    IoFileRedirectTarget, IoRedirect, SourceLocation,
};
use brush_parser::word::{self, WordPiece, WordPieceWithSource};
use brush_parser::{Parser, ParserOptions};

use super::model::{SubCommand, Word};

/// Nesting limit of substitutions; deeper text is unparseable rather than a stack overflow.
const MAX_DEPTH: usize = 64;

/// Bash mode: not POSIX mode, not sh mode (C001-ADR-002; docs/dependencies.md).
fn bash_options() -> ParserOptions {
    ParserOptions {
        posix_mode: false,
        sh_mode: false,
        ..ParserOptions::default()
    }
}

/// Every simple command of `src` at any depth, in the order found; `Err` when it does not parse.
pub(crate) fn subcommands(src: &str) -> Result<Vec<SubCommand>, String> {
    subcommands_at(src, 0)
}

fn subcommands_at(src: &str, depth: usize) -> Result<Vec<SubCommand>, String> {
    if depth > MAX_DEPTH {
        return Err("substitutions nested too deeply".to_owned());
    }
    let options = bash_options();
    let mut parser = Parser::new(std::io::BufReader::new(src.as_bytes()), &options);
    let program = parser.parse_program().map_err(|e| e.to_string())?;
    let mut walker = Walker {
        src,
        depth,
        out: Vec::new(),
    };
    for complete in &program.complete_commands {
        walker.compound_list(complete)?;
    }
    Ok(walker.out)
}

struct Walker<'a> {
    src: &'a str,
    depth: usize,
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
                        if let Some(text) = redirect_nested_text(r) {
                            self.word_nested(&text)?;
                        }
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
        let span = simple.location();
        let base = span.as_ref().map_or(0, |s| s.start.byte_offset);
        let text = span
            .as_ref()
            .and_then(|s| self.src.get(s.start.byte_offset..s.end.byte_offset))
            .unwrap_or_default()
            .to_owned();
        let mut collected = Collected::default();
        for item in simple.prefix.iter().flat_map(|p| p.0.iter()) {
            collected.item(item, base, true);
        }
        if let Some(w) = &simple.word_or_name {
            collected.word(w, base, false);
        }
        for item in simple.suffix.iter().flat_map(|s| s.0.iter()) {
            collected.item(item, base, false);
        }
        self.out.push(SubCommand {
            words: collected.words,
            text,
            redirects: collected.redirects,
        });
        for w in collected.nested {
            self.word_nested(&w)?;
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
                    let found = subcommands_at(inner, self.depth + 1)?;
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

/// The words, redirections and nested texts of one simple command.
#[derive(Default)]
struct Collected {
    words: Vec<Word>,
    redirects: Vec<(String, String)>,
    nested: Vec<String>,
}

impl Collected {
    fn word(&mut self, w: &ast::Word, base: usize, assignment: bool) {
        let start = w
            .location()
            .map_or(0, |s| s.start.byte_offset.saturating_sub(base));
        self.words.push(Word {
            text: w.value.clone(),
            start,
            assignment,
        });
        self.nested.push(w.value.clone());
    }

    fn item(&mut self, item: &CommandPrefixOrSuffixItem, base: usize, in_prefix: bool) {
        match item {
            CommandPrefixOrSuffixItem::Word(w) => self.word(w, base, false),
            // Only assignments before the command name are leading assignments.
            CommandPrefixOrSuffixItem::AssignmentWord(_, w) => self.word(w, base, in_prefix),
            CommandPrefixOrSuffixItem::IoRedirect(r) => {
                self.redirects.push(describe_redirect(r));
                if let Some(text) = redirect_nested_text(r) {
                    self.nested.push(text);
                }
                if let IoRedirect::File(_, _, IoFileRedirectTarget::ProcessSubstitution(_, s)) = r {
                    self.nested.push(format!("$({})", s.list));
                }
            }
            CommandPrefixOrSuffixItem::ProcessSubstitution(kind, s) => {
                let op = match kind {
                    ast::ProcessSubstitutionKind::Read => "<",
                    ast::ProcessSubstitutionKind::Write => ">",
                };
                let start = s
                    .location()
                    .map_or(0, |span| span.start.byte_offset.saturating_sub(base));
                self.words.push(Word {
                    text: format!("{op}({})", s.list),
                    start,
                    assignment: false,
                });
                self.nested.push(format!("$({})", s.list));
            }
        }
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
