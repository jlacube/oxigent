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
use brush_parser::word::{self, Parameter, ParameterExpr, WordPiece, WordPieceWithSource};
use brush_parser::{Parser, ParserOptions, SourceSpan};

use super::model::{
    Kind, SubCommand, Word, collapse, is_brace_name, is_number_word, literal, unquoted,
};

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
        bodies: 0,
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
    /// How many loop or function bodies enclose the current command (§5 "Directory changes").
    bodies: usize,
    out: Vec<SubCommand>,
}

impl Walker<'_> {
    /// Walks `list` as a loop or function body: its subcommands are marked `in_body`.
    fn body(&mut self, list: &CompoundList) -> Result<(), String> {
        self.bodies += 1;
        let walked = self.compound_list(list);
        self.bodies -= 1;
        walked
    }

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
                self.attached(redirects.as_ref().map(|l| l.0.as_slice()))
            }
            // A function's redirections are checked once, whether or not it is called (D-028).
            Command::Function(def) => {
                self.bodies += 1;
                let walked = self.compound(&def.body.0);
                self.bodies -= 1;
                walked?;
                self.attached(def.body.1.as_ref().map(|l| l.0.as_slice()))
            }
        }
    }

    /// The redirections attached to a compound command or a function body (C001-IF-011 §4.6;
    /// defect D-028): file accesses of the command, their substitutions walked, and an
    /// evaluating here-string or here-document emitted as a construct.
    fn attached(&mut self, redirects: Option<&[IoRedirect]>) -> Result<(), String> {
        let Some(redirects) = redirects.filter(|r| !r.is_empty()) else {
            return Ok(());
        };
        self.out.push(SubCommand {
            words: Vec::new(),
            text: String::new(),
            redirects: redirects.iter().map(describe_redirect).collect(),
            kind: Kind::Redirections,
            in_body: self.bodies > 0,
        });
        for r in redirects {
            if let Some(text) = redirect_construct(r) {
                self.construct(text);
            }
            if let Some(text) = redirect_nested_text(r) {
                self.word_nested(&text)?;
            }
        }
        Ok(())
    }

    /// The source text of `loc`, white space collapsed (C001-IF-011 §4.4).
    fn span_text(&self, loc: &SourceSpan) -> String {
        self.src
            .get(loc.start.byte_offset..loc.end.byte_offset)
            .map(collapse)
            .unwrap_or_default()
    }

    /// An evaluating construct with its matching text (C001-IF-011 §4.2; defect D-027).
    fn construct(&mut self, text: String) {
        self.out.push(SubCommand {
            words: Vec::new(),
            text,
            redirects: Vec::new(),
            kind: Kind::Construct,
            in_body: self.bodies > 0,
        });
    }

    /// An arithmetic text, walked as double-quoted text for its substitutions (D-024).
    fn arith_nested(&mut self, text: &str) -> Result<(), String> {
        self.word_nested(&format!("\"{}\"", text.replace('"', "\\\"")))
    }

    #[allow(clippy::too_many_lines)] // one arm per compound kind
    fn compound(&mut self, compound: &CompoundCommand) -> Result<(), String> {
        match compound {
            CompoundCommand::BraceGroup(g) => self.compound_list(&g.list),
            CompoundCommand::Subshell(s) => self.compound_list(&s.list),
            CompoundCommand::ForClause(f) => {
                let values = f.values.as_deref().unwrap_or_default();
                // Item 4: a list word that evaluates, holds an unquoted `(`, or whose value holds
                // a `[` followed later by `$` or a backquote.
                if values.iter().any(|w| {
                    word_evaluates(&w.value)
                        || unquoted_paren(&w.value)
                        || subscript_value(&w.value)
                }) {
                    let end = values
                        .last()
                        .and_then(|w| w.loc.as_ref())
                        .map_or(f.loc.end.byte_offset, |l| l.end.byte_offset);
                    let text = self
                        .src
                        .get(f.loc.start.byte_offset..end)
                        .map(collapse)
                        .unwrap_or_default();
                    self.construct(text);
                }
                for w in values {
                    self.word_nested(&w.value)?;
                }
                self.body(&f.body.list)
            }
            CompoundCommand::ArithmeticForClause(f) => {
                // Item 2: the header, from `for` to the `))` that closes it.
                self.construct(arithmetic_for_header(
                    self.src
                        .get(f.loc.start.byte_offset..f.loc.end.byte_offset)
                        .unwrap_or_default(),
                ));
                for expr in [&f.initializer, &f.condition, &f.updater]
                    .into_iter()
                    .flatten()
                {
                    self.arith_nested(&expr.value)?;
                }
                self.body(&f.body.list)
            }
            CompoundCommand::CaseClause(c) => {
                if word_evaluates(&c.value.value) {
                    self.construct(format!("case {} in", collapse(&c.value.value)));
                }
                self.word_nested(&c.value.value)?;
                for item in &c.cases {
                    if item.patterns.iter().any(|p| word_evaluates(&p.value)) {
                        self.construct(
                            item.patterns
                                .iter()
                                .map(|p| p.value.as_str())
                                .collect::<Vec<_>>()
                                .join("|"),
                        );
                    }
                    for pattern in &item.patterns {
                        self.word_nested(&pattern.value)?;
                    }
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
            // The condition runs again with each pass, as the body does.
            CompoundCommand::WhileClause(w) | CompoundCommand::UntilClause(w) => {
                self.body(&w.0)?;
                self.body(&w.1.list)
            }
            CompoundCommand::Coprocess(c) => {
                // Item 7: `coproc` or `coproc NAME`.
                self.construct(match &c.name {
                    Some(name) => format!("coproc {}", name.value),
                    None => "coproc".to_owned(),
                });
                self.command(&c.body)
            }
            // Item 1: every arithmetic command evaluates; its operands may hold substitutions.
            CompoundCommand::Arithmetic(a) => {
                self.construct(self.span_text(&a.loc));
                self.arith_nested(&a.expr.value)
            }
            CompoundCommand::ExtendedTest(t) => {
                if test_evaluates(&t.expr) {
                    self.construct(self.span_text(&t.loc));
                } else {
                    // §5 "File tests of `[[ … ]]`" (defect D-026).
                    let mut operands = Vec::new();
                    file_test_operands(&t.expr, &mut operands);
                    if !operands.is_empty() {
                        self.out.push(SubCommand {
                            words: operands
                                .into_iter()
                                .map(|text| Word {
                                    text,
                                    start: 0,
                                    assignment: false,
                                    substitution: false,
                                })
                                .collect(),
                            text: self.span_text(&t.loc),
                            redirects: Vec::new(),
                            kind: Kind::FileTests,
                            in_body: self.bodies > 0,
                        });
                    }
                }
                self.test_expr(&t.expr)
            }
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
        // §4.2 "Evaluating subcommands" item 4: a word with an evaluating expansion; items 1 to 3
        // are decided on the words by the model.
        let mut sub = SubCommand {
            words: collected.words,
            text,
            redirects: collected.redirects,
            kind: Kind::Simple,
            in_body: self.bodies > 0,
        };
        // A named file descriptor: a word `{name}` followed directly by a redirection operator
        // in the source text (§5 item 2; the simple command's own span can end before it).
        let named_fd = simple
            .prefix
            .iter()
            .flat_map(|p| p.0.iter())
            .chain(simple.suffix.iter().flat_map(|s| s.0.iter()))
            .filter_map(|item| match item {
                CommandPrefixOrSuffixItem::Word(w) => Some(w),
                _ => None,
            })
            .chain(simple.word_or_name.as_ref())
            .any(|w| {
                is_brace_name(&w.value)
                    && w.loc.as_ref().is_some_and(|l| {
                        self.src
                            .get(l.end.byte_offset..)
                            .is_some_and(|rest| rest.starts_with(['<', '>']))
                    })
            });
        if named_fd || sub.words.iter().any(|w| word_evaluates(&w.text)) || sub.evaluating_form() {
            sub.kind = Kind::Evaluating;
        }
        self.out.push(sub);
        for text in collected.constructs {
            self.construct(text);
        }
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
                // D-024: the operands of parameter expansions and arithmetic texts are parsed
                // again for their substitutions.
                WordPiece::ParameterExpansion(expr) => {
                    let (words, arithmetic) = param_operands(expr);
                    for text in words {
                        self.word_nested(text)?;
                    }
                    for text in arithmetic {
                        self.arith_nested(text)?;
                    }
                }
                WordPiece::ArithmeticExpression(expr) => self.arith_nested(&expr.value)?,
                _ => {}
            }
        }
        Ok(())
    }
}

/// The operand texts of a parameter expansion: (word operands, arithmetic operands).
fn param_operands(expr: &ParameterExpr) -> (Vec<&str>, Vec<&str>) {
    let mut words = Vec::new();
    let mut arithmetic = Vec::new();
    let parameter = match expr {
        ParameterExpr::Parameter { parameter, .. }
        | ParameterExpr::ParameterLength { parameter, .. }
        | ParameterExpr::Transform { parameter, .. } => Some(parameter),
        ParameterExpr::UseDefaultValues {
            parameter,
            default_value: value,
            ..
        }
        | ParameterExpr::AssignDefaultValues {
            parameter,
            default_value: value,
            ..
        }
        | ParameterExpr::IndicateErrorIfNullOrUnset {
            parameter,
            error_message: value,
            ..
        }
        | ParameterExpr::UseAlternativeValue {
            parameter,
            alternative_value: value,
            ..
        }
        | ParameterExpr::RemoveSmallestSuffixPattern {
            parameter,
            pattern: value,
            ..
        }
        | ParameterExpr::RemoveLargestSuffixPattern {
            parameter,
            pattern: value,
            ..
        }
        | ParameterExpr::RemoveSmallestPrefixPattern {
            parameter,
            pattern: value,
            ..
        }
        | ParameterExpr::RemoveLargestPrefixPattern {
            parameter,
            pattern: value,
            ..
        }
        | ParameterExpr::UppercaseFirstChar {
            parameter,
            pattern: value,
            ..
        }
        | ParameterExpr::UppercasePattern {
            parameter,
            pattern: value,
            ..
        }
        | ParameterExpr::LowercaseFirstChar {
            parameter,
            pattern: value,
            ..
        }
        | ParameterExpr::LowercasePattern {
            parameter,
            pattern: value,
            ..
        } => {
            words.extend(value.as_deref());
            Some(parameter)
        }
        ParameterExpr::ReplaceSubstring {
            parameter,
            pattern,
            replacement,
            ..
        } => {
            words.push(pattern.as_str());
            words.extend(replacement.as_deref());
            Some(parameter)
        }
        ParameterExpr::Substring {
            parameter,
            offset,
            length,
            ..
        } => {
            arithmetic.push(offset.value.as_str());
            arithmetic.extend(length.as_ref().map(|l| l.value.as_str()));
            Some(parameter)
        }
        ParameterExpr::VariableNames { .. } | ParameterExpr::MemberKeys { .. } => None,
    };
    if let Some(Parameter::NamedWithIndex { index, .. }) = parameter {
        arithmetic.push(index.as_str());
    }
    (words, arithmetic)
}

/// Whether a word holds an evaluating expansion (C001-IF-011 §5 item 1; defect D-027). A word
/// that does not parse counts as evaluating.
pub(crate) fn word_evaluates(text: &str) -> bool {
    match word::parse(text, &bash_options()) {
        Ok(pieces) => pieces_evaluate(&pieces, text),
        Err(_) => true,
    }
}

fn pieces_evaluate(pieces: &[WordPieceWithSource], text: &str) -> bool {
    pieces.iter().enumerate().any(|(i, p)| match &p.piece {
        WordPiece::ArithmeticExpression(_) => true,
        WordPiece::DoubleQuotedSequence(seq) | WordPiece::GettextDoubleQuotedSequence(seq) => {
            pieces_evaluate(seq, text)
        }
        WordPiece::ParameterExpansion(expr) => {
            // zsh reads an unbraced `$name[` as a subscript.
            let braced = text
                .get(p.start_index..p.end_index)
                .is_some_and(|s| s.starts_with("${"));
            let subscript_follows = !braced
                && matches!(
                    pieces.get(i + 1).map(|n| &n.piece),
                    Some(WordPiece::Text(t)) if t.starts_with('[')
                );
            subscript_follows || param_evaluates(expr)
        }
        _ => false,
    })
}

/// Whether a braced parameter expansion has none of the plain forms of §5 item 1.
fn param_evaluates(expr: &ParameterExpr) -> bool {
    let plain = |parameter: &Parameter, indirect: bool| {
        !indirect && !matches!(parameter, Parameter::NamedWithIndex { .. })
    };
    let operand = |value: &Option<String>| value.as_deref().is_some_and(word_evaluates);
    match expr {
        ParameterExpr::Parameter {
            parameter,
            indirect,
        }
        | ParameterExpr::ParameterLength {
            parameter,
            indirect,
        } => !plain(parameter, *indirect),
        ParameterExpr::UseDefaultValues {
            parameter,
            indirect,
            default_value: value,
            ..
        }
        | ParameterExpr::IndicateErrorIfNullOrUnset {
            parameter,
            indirect,
            error_message: value,
            ..
        }
        | ParameterExpr::UseAlternativeValue {
            parameter,
            indirect,
            alternative_value: value,
            ..
        }
        | ParameterExpr::RemoveSmallestSuffixPattern {
            parameter,
            indirect,
            pattern: value,
        }
        | ParameterExpr::RemoveLargestSuffixPattern {
            parameter,
            indirect,
            pattern: value,
        }
        | ParameterExpr::RemoveSmallestPrefixPattern {
            parameter,
            indirect,
            pattern: value,
        }
        | ParameterExpr::RemoveLargestPrefixPattern {
            parameter,
            indirect,
            pattern: value,
        }
        | ParameterExpr::UppercaseFirstChar {
            parameter,
            indirect,
            pattern: value,
        }
        | ParameterExpr::UppercasePattern {
            parameter,
            indirect,
            pattern: value,
        }
        | ParameterExpr::LowercaseFirstChar {
            parameter,
            indirect,
            pattern: value,
        }
        | ParameterExpr::LowercasePattern {
            parameter,
            indirect,
            pattern: value,
        } => !plain(parameter, *indirect) || operand(value),
        ParameterExpr::ReplaceSubstring {
            parameter,
            indirect,
            pattern,
            replacement,
            ..
        } => !plain(parameter, *indirect) || word_evaluates(pattern) || operand(replacement),
        ParameterExpr::AssignDefaultValues { .. }
        | ParameterExpr::Substring { .. }
        | ParameterExpr::Transform { .. }
        | ParameterExpr::VariableNames { .. }
        | ParameterExpr::MemberKeys { .. } => true,
    }
}

/// Whether a `[[ … ]]` is an evaluating construct (§4.2 item 3): `-v` or `-R`, an arithmetic
/// operator beside a word that is no number word, or an operand with an evaluating expansion.
/// The operands of the file tests of a `[[ … ]]` expression, as written: the word of each unary
/// file test and both words of `-ef`, `-nt` and `-ot` (§5 table, `test` row).
fn file_test_operands(expr: &ast::ExtendedTestExpr, out: &mut Vec<String>) {
    use ast::{BinaryPredicate as B, UnaryPredicate as U};
    match expr {
        ast::ExtendedTestExpr::And(a, b) | ast::ExtendedTestExpr::Or(a, b) => {
            file_test_operands(a, out);
            file_test_operands(b, out);
        }
        ast::ExtendedTestExpr::Not(e) | ast::ExtendedTestExpr::Parenthesized(e) => {
            file_test_operands(e, out);
        }
        ast::ExtendedTestExpr::UnaryTest(predicate, w) => {
            let file = !matches!(
                predicate,
                U::FdIsOpenTerminal
                    | U::ShellOptionEnabled
                    | U::ShellVariableIsSetAndAssigned
                    | U::ShellVariableIsSetAndNameRef
                    | U::StringHasZeroLength
                    | U::StringHasNonZeroLength
            );
            if file {
                out.push(w.value.clone());
            }
        }
        ast::ExtendedTestExpr::BinaryTest(predicate, a, b) => {
            if matches!(
                predicate,
                B::FilesReferToSameDeviceAndInodeNumbers
                    | B::LeftFileIsNewerOrExistsWhenRightDoesNot
                    | B::LeftFileIsOlderOrDoesNotExistWhenRightDoes
            ) {
                out.push(a.value.clone());
                out.push(b.value.clone());
            }
        }
    }
}

fn test_evaluates(expr: &ast::ExtendedTestExpr) -> bool {
    match expr {
        ast::ExtendedTestExpr::And(a, b) | ast::ExtendedTestExpr::Or(a, b) => {
            test_evaluates(a) || test_evaluates(b)
        }
        ast::ExtendedTestExpr::Not(e) | ast::ExtendedTestExpr::Parenthesized(e) => {
            test_evaluates(e)
        }
        ast::ExtendedTestExpr::UnaryTest(predicate, w) => {
            matches!(
                predicate,
                ast::UnaryPredicate::ShellVariableIsSetAndAssigned
                    | ast::UnaryPredicate::ShellVariableIsSetAndNameRef
            ) || word_evaluates(&w.value)
        }
        ast::ExtendedTestExpr::BinaryTest(predicate, a, b) => {
            let arithmetic = matches!(
                predicate,
                ast::BinaryPredicate::ArithmeticEqualTo
                    | ast::BinaryPredicate::ArithmeticNotEqualTo
                    | ast::BinaryPredicate::ArithmeticLessThan
                    | ast::BinaryPredicate::ArithmeticLessThanOrEqualTo
                    | ast::BinaryPredicate::ArithmeticGreaterThan
                    | ast::BinaryPredicate::ArithmeticGreaterThanOrEqualTo
            );
            (arithmetic && !(is_number_word(&a.value) && is_number_word(&b.value)))
                || word_evaluates(&a.value)
                || word_evaluates(&b.value)
        }
    }
}

/// Whether the word holds an unquoted `(` (zsh glob qualifiers run code; §4.2 item 4).
fn unquoted_paren(text: &str) -> bool {
    literal(text).is_none() && collapse(text).contains('(') && {
        let mut quote = None;
        let mut escaped = false;
        text.chars().any(|c| {
            if escaped {
                escaped = false;
                return false;
            }
            match (quote, c) {
                (None, '\\') => escaped = true,
                (None, '\'' | '"') => quote = Some(c),
                (Some(q), _) if c == q => quote = None,
                (None, '(') => return true,
                _ => {}
            }
            false
        })
    }
}

/// Whether the word's value holds a `[` followed later by `$` or a backquote (§4.2 item 4 of
/// "Evaluating constructs", item 3 of "Evaluating subcommands").
pub(crate) fn subscript_value(text: &str) -> bool {
    let value = literal(text).unwrap_or_else(|| unquoted(text));
    value
        .find('[')
        .is_some_and(|i| value[i..].contains('$') || value[i..].contains('`'))
}

/// The header of an arithmetic `for` in `text` (the whole command): from `for` to the `))` that
/// closes its `(( …; …; … ))`, white space collapsed.
fn arithmetic_for_header(text: &str) -> String {
    let Some(open) = text.find("((") else {
        return collapse(text);
    };
    let mut depth = 0usize;
    for (i, c) in text.char_indices().skip_while(|(i, _)| *i < open) {
        match c {
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return collapse(&text[..=i]);
                }
            }
            _ => {}
        }
    }
    collapse(text)
}

/// The construct of an evaluating here-string or here-document (§4.2 item 6, §4.4).
fn redirect_construct(r: &IoRedirect) -> Option<String> {
    match r {
        IoRedirect::HereString(_, w) if word_evaluates(&w.value) => {
            Some(format!("<<< {}", collapse(&w.value)))
        }
        IoRedirect::HereDocument(_, doc)
            if doc.requires_expansion
                && word_evaluates(&format!("\"{}\"", doc.doc.value.replace('"', "\\\""))) =>
        {
            Some(format!(
                "<<{}{}\n{}",
                if doc.remove_tabs { "-" } else { "" },
                doc.here_end.value,
                doc.doc.value
            ))
        }
        _ => None,
    }
}

/// The words, redirections and nested texts of one simple command.
#[derive(Default)]
struct Collected {
    words: Vec<Word>,
    redirects: Vec<(String, String)>,
    nested: Vec<String>,
    /// Evaluating here-strings and here-documents (§4.2 item 6).
    constructs: Vec<String>,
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
            substitution: false,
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
                if let Some(text) = redirect_construct(r) {
                    self.constructs.push(text);
                }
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
                    substitution: true,
                });
                self.nested.push(format!("$({})", s.list));
            }
        }
    }
}

/// Whether `src` parses and one of its own simple or compound commands carries a redirection
/// other than a here-document or a here-string (C001-IF-011 §3 "Bash rules that name a
/// redirection"); substitutions are not entered.
pub(crate) fn names_redirection(src: &str) -> bool {
    let options = bash_options();
    let mut parser = Parser::new(std::io::BufReader::new(src.as_bytes()), &options);
    let Ok(program) = parser.parse_program() else {
        return false;
    };
    program.complete_commands.iter().any(list_redirects)
}

fn is_file_redirect(r: &IoRedirect) -> bool {
    !matches!(r, IoRedirect::HereDocument(..) | IoRedirect::HereString(..))
}

fn list_redirects(list: &CompoundList) -> bool {
    list.0.iter().any(|item| {
        let and_or = &item.0;
        std::iter::once(&and_or.first)
            .chain(and_or.additional.iter().map(|next| match next {
                ast::AndOr::And(p) | ast::AndOr::Or(p) => p,
            }))
            .any(|pipeline| pipeline.seq.iter().any(command_redirects))
    })
}

fn command_redirects(command: &Command) -> bool {
    match command {
        Command::Simple(simple) => simple
            .prefix
            .iter()
            .flat_map(|p| p.0.iter())
            .chain(simple.suffix.iter().flat_map(|s| s.0.iter()))
            .any(|item| {
                matches!(item, CommandPrefixOrSuffixItem::IoRedirect(r) if is_file_redirect(r))
            }),
        Command::Compound(compound, redirects) => {
            redirects
                .as_ref()
                .is_some_and(|list| list.0.iter().any(is_file_redirect))
                || compound_redirects(compound)
        }
        Command::Function(def) => {
            def.body
                .1
                .as_ref()
                .is_some_and(|list| list.0.iter().any(is_file_redirect))
                || compound_redirects(&def.body.0)
        }
    }
}

fn compound_redirects(compound: &CompoundCommand) -> bool {
    match compound {
        CompoundCommand::BraceGroup(g) => list_redirects(&g.list),
        CompoundCommand::Subshell(s) => list_redirects(&s.list),
        CompoundCommand::ForClause(f) => list_redirects(&f.body.list),
        CompoundCommand::ArithmeticForClause(f) => list_redirects(&f.body.list),
        CompoundCommand::CaseClause(c) => c
            .cases
            .iter()
            .filter_map(|item| item.cmd.as_ref())
            .any(list_redirects),
        CompoundCommand::IfClause(i) => {
            list_redirects(&i.condition)
                || list_redirects(&i.then)
                || i.elses.iter().flatten().any(|e| {
                    e.condition.as_ref().is_some_and(list_redirects) || list_redirects(&e.body)
                })
        }
        CompoundCommand::WhileClause(w) | CompoundCommand::UntilClause(w) => {
            list_redirects(&w.0) || list_redirects(&w.1.list)
        }
        CompoundCommand::Coprocess(c) => command_redirects(&c.body),
        CompoundCommand::Arithmetic(_) | CompoundCommand::ExtendedTest(_) => false,
    }
}

/// The text of a redirection that may hold a command substitution: a file target, a here
/// string, or the body of a here-document with an unquoted delimiter.
fn redirect_nested_text(r: &IoRedirect) -> Option<String> {
    match r {
        // A duplication's WORD is walked too (`>&$(cmd)`, defect D-037).
        IoRedirect::File(
            _,
            _,
            IoFileRedirectTarget::Filename(w) | IoFileRedirectTarget::Duplicate(w),
        ) => Some(w.value.clone()),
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
