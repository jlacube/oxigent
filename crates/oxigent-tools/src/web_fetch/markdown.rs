//! HTML-to-Markdown conversion for WebFetch (C001-REQ-0608).
//!
//! Candidate B of C001-ADR-005: an own converter over the `html5ever` tokenizer, adopted because
//! `htmd` failed the robustness gate of C001-T-005 (docs/dependencies.md). The tokenizer streams
//! tokens without building a tree, and the converter keeps only small state stacks with fixed
//! caps, so nesting depth costs neither stack nor quadratic time (C001-DOD-024).
//!
//! Output rules (C001-ADR-005 rule 2): ATX headings, fenced code blocks, inline links; the
//! content of `script`, `style`, `noscript`, `template`, `iframe`, `head` (and `title`) is dropped.

use std::cell::RefCell;

use html5ever::TokenizerResult;
use html5ever::tendril::StrTendril;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{
    BufferQueue, Tag, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts,
};

/// Elements whose content is dropped.
const DROPPED: [&str; 7] = [
    "script", "style", "noscript", "template", "iframe", "head", "title",
];

/// Nesting levels of lists and quotes that still add indentation or a quote marker; deeper
/// levels are written at this level, so output stays proportional to the input.
const MAX_INDENT_LEVELS: usize = 32;

/// Output cap in bytes; conversion stops once it is reached.
const MAX_OUTPUT_BYTES: usize = 32 * 1024 * 1024;

/// Returns the text handed to the secondary request: HTML (`text/html`) is converted to
/// Markdown, any other media type passes unchanged (C001-TS-0618, C001-TS-0619).
///
/// ```
/// use oxigent_tools::web_fetch::markdown::page_text;
///
/// assert_eq!(page_text("text/html; charset=utf-8", "<h1>Install</h1>"), "# Install\n");
/// assert_eq!(page_text("text/markdown", "<b>kept</b>"), "<b>kept</b>");
/// ```
pub fn page_text(media_type: &str, decoded: &str) -> String {
    if is_html(media_type) {
        html_to_markdown(decoded)
    } else {
        decoded.to_owned()
    }
}

/// Converts decoded HTML text to Markdown. Never panics; malformed HTML is converted on a best
/// effort basis. A non-empty result ends with one newline.
///
/// ```
/// use oxigent_tools::web_fetch::markdown::html_to_markdown;
///
/// let md = html_to_markdown("<p>Run <code>cargo add oxigent</code></p><script>x()</script>");
/// assert_eq!(md, "Run `cargo add oxigent`\n");
/// ```
pub fn html_to_markdown(html: &str) -> String {
    let sink = Sink(RefCell::new(Converter::default()));
    let tokenizer = Tokenizer::new(sink, TokenizerOpts::default());
    let input = BufferQueue::default();
    input.push_back(StrTendril::from_slice(html));
    // The sink never returns `Script`, so one feed consumes the whole input.
    while let TokenizerResult::Script(()) = tokenizer.feed(&input) {}
    tokenizer.end();
    tokenizer.sink.0.into_inner().finish()
}

fn is_html(media_type: &str) -> bool {
    media_type
        .split(';')
        .next()
        .is_some_and(|essence| essence.trim().eq_ignore_ascii_case("text/html"))
}

struct Sink(RefCell<Converter>);

impl TokenSink for Sink {
    type Handle = ();

    fn process_token(&self, token: Token, _line_number: u64) -> TokenSinkResult<()> {
        let mut conv = self.0.borrow_mut();
        match token {
            Token::TagToken(tag) => conv.tag(&tag),
            Token::CharacterTokens(text) => {
                conv.text(&text);
                TokenSinkResult::Continue
            }
            _ => TokenSinkResult::Continue,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ListKind {
    Bullet,
    Ordered(u64),
}

/// A table being collected: rows of cells.
#[derive(Default)]
struct Table {
    rows: Vec<Vec<String>>,
    row: Option<Vec<String>>,
    cell: Option<String>,
}

#[derive(Default)]
struct Converter {
    out: String,
    /// Depth inside dropped elements.
    skip: usize,
    /// A whitespace run was seen and one space is owed before the next text.
    pending_space: bool,
    lists: Vec<ListKind>,
    /// List levels beyond `MAX_INDENT_LEVELS`, counted so their end tags balance.
    lists_overflow: usize,
    quote: usize,
    /// Inside `<pre>`: the fence is written lazily so a `<code class="language-…">` can name it.
    pre: Option<PreState>,
    /// Inline code text being collected (outside `<pre>`).
    code: Option<String>,
    /// Link targets of the open `<a>` elements (`None`: no usable `href`).
    links: Vec<Option<String>>,
    table: Option<Table>,
    /// List marker of the current item, written with the item's first content so empty items
    /// cost nothing.
    pending_marker: Option<String>,
    full: bool,
}

struct PreState {
    lang: Option<String>,
    started: bool,
    depth: usize,
}

impl Converter {
    fn tag(&mut self, tag: &Tag) -> TokenSinkResult<()> {
        let name: &str = &tag.name;
        let start = tag.kind == TagKind::StartTag;
        if DROPPED.contains(&name) {
            if start && !tag.self_closing {
                self.skip += 1;
                return match name {
                    "script" => TokenSinkResult::RawData(RawKind::ScriptData),
                    "style" | "iframe" | "noscript" => TokenSinkResult::RawData(RawKind::Rawtext),
                    "title" => TokenSinkResult::RawData(RawKind::Rcdata),
                    _ => TokenSinkResult::Continue,
                };
            }
            if !start {
                self.skip = self.skip.saturating_sub(1);
            }
            return TokenSinkResult::Continue;
        }
        if self.skip > 0 || self.full {
            return TokenSinkResult::Continue;
        }
        if start {
            self.start_tag(name, tag);
        } else {
            self.end_tag(name);
        }
        TokenSinkResult::Continue
    }

    fn start_tag(&mut self, name: &str, tag: &Tag) {
        if let Some(pre) = &mut self.pre {
            match name {
                "pre" => pre.depth += 1,
                "code" if !pre.started && pre.lang.is_none() => pre.lang = language(tag),
                "br" => self.text("\n"),
                _ => {}
            }
            return;
        }
        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.block_break();
                let level = usize::from(name.as_bytes()[1] - b'0');
                self.write_markup(&"#".repeat(level));
                self.write_markup(" ");
                self.pending_space = false;
            }
            "p" | "div" | "section" | "article" | "header" | "footer" | "main" | "nav"
            | "aside" | "figure" | "figcaption" | "address" | "details" | "summary" | "dl"
            | "dt" | "dd" | "form" | "fieldset" => self.block_break(),
            "blockquote" => {
                self.block_break();
                self.quote += 1;
            }
            "ul" | "ol" => {
                if self.lists.is_empty() {
                    self.block_break();
                } else {
                    self.line_break();
                }
                if self.lists.len() >= MAX_INDENT_LEVELS {
                    self.lists_overflow += 1;
                } else if name == "ol" {
                    let first = attr(tag, "start")
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(1);
                    self.lists.push(ListKind::Ordered(first));
                } else {
                    self.lists.push(ListKind::Bullet);
                }
            }
            "li" => self.list_item(),
            "pre" => {
                self.block_break();
                self.pre = Some(PreState {
                    lang: None,
                    started: false,
                    depth: 1,
                });
            }
            "code" | "kbd" | "samp" | "tt" if self.code.is_none() => {
                self.flush_space();
                self.code = Some(String::new());
            }
            "strong" | "b" => {
                self.flush_space();
                self.write_markup("**");
            }
            "em" | "i" => {
                self.flush_space();
                self.write_markup("*");
            }
            "a" => {
                let href = attr(tag, "href").filter(|h| !h.trim().is_empty());
                if href.is_some() {
                    self.flush_space();
                    self.write_markup("[");
                }
                self.links.push(href);
            }
            "img" => {
                if let Some(src) = attr(tag, "src") {
                    self.flush_space();
                    let alt = attr(tag, "alt").unwrap_or_default();
                    let alt = collapse(&alt);
                    self.write_markup(&format!("![{}]({})", alt.trim(), src.trim()));
                }
            }
            "br" => self.line_break(),
            "hr" => {
                self.block_break();
                self.write_markup("---");
                self.block_break();
            }
            "table" => {
                self.block_break();
                self.table = Some(Table::default());
            }
            "tr" => {
                if let Some(t) = &mut self.table {
                    finish_row(t);
                    t.row = Some(Vec::new());
                }
            }
            "td" | "th" => {
                if let Some(t) = &mut self.table {
                    finish_cell(t);
                    if t.row.is_none() {
                        t.row = Some(Vec::new());
                    }
                    t.cell = Some(String::new());
                    self.pending_space = false;
                }
            }
            _ => {}
        }
    }

    fn end_tag(&mut self, name: &str) {
        if let Some(pre) = &mut self.pre {
            if name == "pre" {
                pre.depth -= 1;
                if pre.depth == 0 {
                    self.close_pre();
                }
            }
            return;
        }
        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" | "div" | "section" | "article"
            | "header" | "footer" | "main" | "nav" | "aside" | "figure" | "figcaption"
            | "address" | "details" | "summary" | "dl" | "dt" | "dd" | "form" | "fieldset" => {
                self.block_break();
            }
            "blockquote" => {
                self.block_break();
                self.quote = self.quote.saturating_sub(1);
            }
            "ul" | "ol" => {
                if self.lists_overflow > 0 {
                    self.lists_overflow -= 1;
                } else if self.lists.pop().is_some() {
                    if self.lists.is_empty() {
                        self.block_break();
                    } else {
                        self.line_break();
                    }
                }
            }
            "li" => self.line_break(),
            "code" | "kbd" | "samp" | "tt" => {
                if let Some(code) = self.code.take() {
                    let code = code.trim();
                    if !code.is_empty() {
                        let fence = "`".repeat(longest_run(code, '`') + 1);
                        self.write_markup(&format!("{fence}{code}{fence}"));
                    }
                }
            }
            "strong" | "b" => self.write_markup("**"),
            "em" | "i" => self.write_markup("*"),
            "a" => {
                if let Some(Some(href)) = self.links.pop() {
                    self.write_markup(&format!("]({})", href.trim()));
                }
            }
            "td" | "th" => {
                if let Some(t) = &mut self.table {
                    finish_cell(t);
                }
            }
            "tr" => {
                if let Some(t) = &mut self.table {
                    finish_row(t);
                }
            }
            "table" => {
                if let Some(t) = self.table.take() {
                    self.write_table(t);
                }
            }
            _ => {}
        }
    }

    fn text(&mut self, text: &str) {
        if self.skip > 0 || self.full {
            return;
        }
        if let Some(pre) = &mut self.pre {
            let mut text = text;
            if !pre.started {
                let lang = pre.lang.take().unwrap_or_default();
                pre.started = true;
                // A newline right after `<pre>` is not content.
                text = text.strip_prefix('\n').unwrap_or(text);
                self.write_markup(&format!("```{lang}\n"));
            }
            self.write_raw(text);
            return;
        }
        if let Some(code) = &mut self.code {
            let collapsed = collapse(text);
            if !(code.ends_with(' ') && collapsed.starts_with(' ')) {
                code.push_str(&collapsed);
            } else {
                code.push_str(&collapsed[1..]);
            }
            return;
        }
        let collapsed = collapse(text);
        let body = collapsed.trim_matches(' ');
        if collapsed.starts_with(' ') {
            self.pending_space = true;
        }
        if !body.is_empty() {
            self.flush_space();
            self.write_raw(body);
            if collapsed.ends_with(' ') {
                self.pending_space = true;
            }
        }
    }

    fn list_item(&mut self) {
        self.line_break();
        let depth = self.lists.len();
        let marker = match self.lists.last_mut() {
            Some(ListKind::Ordered(n)) => {
                let m = format!("{n}. ");
                *n += 1;
                m
            }
            _ => "- ".to_owned(),
        };
        let indent = "  ".repeat(depth.saturating_sub(1));
        self.pending_marker = Some(format!("{indent}{marker}"));
        self.pending_space = false;
    }

    fn close_pre(&mut self) {
        let Some(pre) = self.pre.take() else { return };
        if !pre.started {
            let lang = pre.lang.unwrap_or_default();
            self.write_markup(&format!("```{lang}\n"));
        }
        if !self.out.ends_with('\n') {
            self.write_raw("\n");
        }
        self.write_raw("```");
        self.block_break();
    }

    fn write_table(&mut self, mut t: Table) {
        finish_row(&mut t);
        let rows: Vec<Vec<String>> = t.rows.into_iter().filter(|r| !r.is_empty()).collect();
        let Some(width) = rows.iter().map(Vec::len).max() else {
            return;
        };
        let mut text = String::new();
        for (i, row) in rows.iter().enumerate() {
            text.push('|');
            for c in 0..width {
                let cell = row.get(c).map(String::as_str).unwrap_or("");
                text.push(' ');
                text.push_str(&cell.replace('|', "\\|"));
                text.push_str(" |");
            }
            text.push('\n');
            if i == 0 {
                text.push('|');
                for _ in 0..width {
                    text.push_str(" --- |");
                }
                text.push('\n');
            }
        }
        self.block_break();
        self.write_raw(&text);
        self.block_break();
    }

    /// Writes the owed space unless at the start of a line or of a cell.
    fn flush_space(&mut self) {
        if !self.pending_space {
            return;
        }
        self.pending_space = false;
        if let Some(cell) = self.table.as_mut().and_then(|t| t.cell.as_mut()) {
            if !cell.is_empty() {
                cell.push(' ');
            }
            return;
        }
        if !(self.out.is_empty() || self.out.ends_with('\n') || self.out.ends_with(' ')) {
            self.write_raw(" ");
        }
    }

    fn write_markup(&mut self, s: &str) {
        self.write_raw(s);
    }

    /// Appends `s` to the open table cell or to the output, writing the quote prefix at the
    /// start of each output line.
    fn write_raw(&mut self, s: &str) {
        if s.is_empty() || self.full {
            return;
        }
        if let Some(cell) = self.table.as_mut().and_then(|t| t.cell.as_mut()) {
            for (i, line) in s.split('\n').enumerate() {
                if i > 0 && !cell.ends_with(' ') && !cell.is_empty() {
                    cell.push(' ');
                }
                cell.push_str(line);
            }
            return;
        }
        let quote = self.quote.min(MAX_INDENT_LEVELS);
        if let Some(marker) = self.pending_marker.take() {
            if s.trim_start_matches('\n').is_empty() {
                self.pending_marker = Some(marker);
                return;
            }
            if !(self.out.is_empty() || self.out.ends_with('\n')) {
                self.out.push('\n');
            }
            push_quote(&mut self.out, quote);
            self.out.push_str(&marker);
        }
        if quote == 0 {
            // Fast path: no line prefix to insert.
            self.out.push_str(s);
        } else {
            for (i, line) in s.split('\n').enumerate() {
                if i > 0 {
                    self.out.push('\n');
                }
                if line.is_empty() {
                    continue;
                }
                if self.out.is_empty() || self.out.ends_with('\n') {
                    push_quote(&mut self.out, quote);
                }
                self.out.push_str(line);
            }
        }
        if self.out.len() >= MAX_OUTPUT_BYTES {
            self.full = true;
        }
    }

    /// Ends the current line.
    fn line_break(&mut self) {
        self.pending_space = false;
        self.pending_marker = None;
        if let Some(cell) = self.table.as_mut().and_then(|t| t.cell.as_mut()) {
            if !cell.is_empty() && !cell.ends_with(' ') {
                cell.push(' ');
            }
            return;
        }
        if !self.out.is_empty() && !self.out.ends_with('\n') {
            self.trim_trailing_spaces();
            self.out.push('\n');
        }
    }

    /// Ends the current block: one blank line, or one line break inside a list or a cell.
    fn block_break(&mut self) {
        if !self.lists.is_empty() || self.table.as_ref().is_some_and(|t| t.cell.is_some()) {
            self.line_break();
            return;
        }
        self.pending_space = false;
        if self.out.is_empty() {
            return;
        }
        self.trim_trailing_spaces();
        while !self.out.ends_with("\n\n") {
            self.out.push('\n');
        }
    }

    fn trim_trailing_spaces(&mut self) {
        let trimmed = self.out.trim_end_matches([' ', '\t']).len();
        self.out.truncate(trimmed);
    }

    fn finish(mut self) -> String {
        if let Some(t) = self.table.take() {
            self.write_table(t);
        }
        if self.pre.is_some() {
            self.close_pre();
        }
        let end = self.out.trim_end().len();
        self.out.truncate(end);
        if !self.out.is_empty() {
            self.out.push('\n');
        }
        self.out
    }
}

fn push_quote(out: &mut String, levels: usize) {
    for _ in 0..levels {
        out.push_str("> ");
    }
}

fn finish_cell(t: &mut Table) {
    if let Some(cell) = t.cell.take() {
        t.row
            .get_or_insert_with(Vec::new)
            .push(cell.trim().to_owned());
    }
}

fn finish_row(t: &mut Table) {
    finish_cell(t);
    if let Some(row) = t.row.take() {
        t.rows.push(row);
    }
}

fn attr(tag: &Tag, name: &str) -> Option<String> {
    tag.attrs
        .iter()
        .find(|a| &*a.name.local == name)
        .map(|a| a.value.to_string())
}

/// The language of `<code class="language-x">` (or `lang-x`).
fn language(tag: &Tag) -> Option<String> {
    let class = attr(tag, "class")?;
    class.split_ascii_whitespace().find_map(|c| {
        c.strip_prefix("language-")
            .or_else(|| c.strip_prefix("lang-"))
            .filter(|l| {
                !l.is_empty()
                    && l.chars()
                        .all(|ch| ch.is_ascii_alphanumeric() || "+-_#.".contains(ch))
            })
            .map(str::to_owned)
    })
}

/// HTML inter-element white space (ASCII space, tab, LF, FF, CR).
fn is_html_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\x0c' | '\r')
}

/// Collapses every run of HTML white space to one space.
fn collapse(text: &str) -> String {
    // `split_ascii_whitespace` splits on exactly the HTML white space characters.
    let mut out = String::with_capacity(text.len());
    if text.starts_with(is_html_space) {
        out.push(' ');
    }
    for (i, word) in text.split_ascii_whitespace().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    if text.ends_with(is_html_space) && !out.ends_with(' ') {
        out.push(' ');
    }
    out
}

fn longest_run(text: &str, ch: char) -> usize {
    let mut best = 0;
    let mut run = 0;
    for c in text.chars() {
        if c == ch {
            run += 1;
            best = best.max(run);
        } else {
            run = 0;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_type_essence_decides() {
        assert!(is_html("text/html"));
        assert!(is_html("Text/HTML ; charset=utf-8"));
        assert!(!is_html("text/markdown"));
        assert!(!is_html("application/xhtml+xml"));
    }

    #[test]
    fn empty_and_whitespace_input() {
        assert_eq!(html_to_markdown(""), "");
        assert_eq!(html_to_markdown("  \n <p> </p> "), "");
    }

    #[test]
    fn whitespace_collapses_outside_pre() {
        assert_eq!(html_to_markdown("<p>a \n\t b</p>"), "a b\n");
        assert_eq!(
            html_to_markdown("<pre>a  \n b</pre>"),
            "```\na  \n b\n```\n"
        );
    }

    #[test]
    fn unclosed_elements_are_closed_at_the_end() {
        assert_eq!(html_to_markdown("<pre><code>x"), "```\nx\n```\n");
        assert_eq!(html_to_markdown("<b>bold"), "**bold\n");
        assert_eq!(html_to_markdown("<table><tr><td>a"), "| a |\n| --- |\n");
    }

    #[test]
    fn stray_end_tags_are_ignored() {
        assert_eq!(
            html_to_markdown("</ul></li></blockquote></a>text"),
            "text\n"
        );
    }

    #[test]
    fn link_without_href_keeps_text() {
        assert_eq!(html_to_markdown("<a name=x>anchor</a>"), "anchor\n");
    }

    #[test]
    fn ordered_list_start_attribute() {
        assert_eq!(html_to_markdown("<ol start=3><li>c</li></ol>"), "3. c\n");
    }

    #[test]
    fn deep_quote_nesting_is_capped() {
        let html = format!(
            "{}q{}",
            "<blockquote>".repeat(1000),
            "</blockquote>".repeat(1000)
        );
        let out = html_to_markdown(&html);
        assert_eq!(out, format!("{}q\n", "> ".repeat(MAX_INDENT_LEVELS)));
    }
}
