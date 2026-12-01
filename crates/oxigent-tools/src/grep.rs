//! The Grep tool (C001-COMP-011; C001-T-060, C001-T-061; C001-IF-012 §8, C001-IF-013;
//! C001-ADR-006 items 3, 4).
//!
//! Searches file contents in-process with ripgrep's library crates (no `rg` executable,
//! C001-REQ-0451): ripgrep's regex syntax (C001-REQ-0438), `-i` (C001-REQ-0445) and `multiline`
//! with `.` matching a line feed (C001-REQ-0446); `glob` and `type` filters with ripgrep's
//! semantics and default type table, an unknown type refused before any file is opened
//! (C001-REQ-0443, C001-REQ-0444, C001-REQ-0454). The walk honours `.gitignore` (also outside a
//! git repository), `.git/info/exclude` and the global git excludes file, skips `.git` and
//! searches hidden files (C001-REQ-0449). Binary files are skipped at their first NUL byte; no
//! memory maps. An invalid pattern gives the regex engine's diagnostic (C001-REQ-0450). Files a
//! Read deny rule matches are left out (C001-REQ-0747).
//!
//! Output by `output_mode` (C001-REQ-0439 to C001-REQ-0442): `files_with_matches` (absolute
//! paths, most recently modified first), `content` (`<path>:<line>:<text>`, context lines
//! `<path>-<line>-<text>`, `--` between groups), `count` (`<path>:<count>`, then
//! `Total: <n> matches in <m> files`). Entries are paged by `offset` and `head_limit`
//! (C001-REQ-0447, C001-REQ-0448).

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use grep_regex::RegexMatcherBuilder;
use grep_searcher::{BinaryDetection, Searcher, SearcherBuilder, Sink, SinkContext, SinkMatch};
use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::seam::BoxFuture;
use oxigent_protocol::ToolErrorKind;
use serde_json::{Value, json};

use crate::glob::{ReadDenied, search_root};
use crate::write::output;

/// The tool's description for the model.
pub const DESCRIPTION: &str = "Searches file contents with a regular expression (ripgrep syntax). \
output_mode files_with_matches (default) lists matching files, content shows matching lines with \
line numbers (-A, -B, -C for context), count gives match counts. Filter with glob or type; -i for \
case-insensitive, multiline to match across lines; page with offset and head_limit.";

/// The tool's input schema (C001-IF-013).
#[must_use]
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "required": ["pattern"],
        "properties": {
            "pattern": {"type": "string", "minLength": 1},
            "path": {"type": "string"},
            "glob": {"type": "string"},
            "type": {"type": "string"},
            "output_mode": {"enum": ["files_with_matches", "content", "count"]},
            "-A": {"type": "integer", "minimum": 0},
            "-B": {"type": "integer", "minimum": 0},
            "-C": {"type": "integer", "minimum": 0},
            "-i": {"type": "boolean"},
            "multiline": {"type": "boolean"},
            "head_limit": {"type": "integer", "minimum": 0},
            "offset": {"type": "integer", "minimum": 0}
        },
        "additionalProperties": false
    })
}

/// The Grep tool of one session.
#[derive(Clone)]
pub struct GrepTool {
    denied: Option<ReadDenied>,
}

impl std::fmt::Debug for GrepTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GrepTool").finish_non_exhaustive()
    }
}

impl GrepTool {
    /// The tool; `denied` leaves out files a Read deny rule matches.
    #[must_use]
    pub fn new(denied: Option<ReadDenied>) -> Self {
        Self { denied }
    }
}

impl ToolHandler for GrepTool {
    fn name(&self) -> &str {
        "Grep"
    }

    fn read_only(&self) -> bool {
        true
    }

    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let tool = self.clone();
        Box::pin(async move {
            tokio::task::spawn_blocking(move || tool.grep(&input, &ctx.cwd))
                .await
                .map_err(|e| e.to_string())
        })
    }
}

/// One file's lines: (line number, is a match, text).
type FileLines = Vec<(u64, bool, String)>;

/// Collects the matching and context lines of one file.
struct Collect {
    lines: FileLines,
    breaks: Vec<usize>,
    matches: u64,
}

impl Sink for Collect {
    type Error = std::io::Error;

    fn matched(&mut self, _s: &Searcher, mat: &SinkMatch<'_>) -> Result<bool, Self::Error> {
        let first = mat.line_number().unwrap_or(0);
        for (i, line) in mat.lines().enumerate() {
            let text = String::from_utf8_lossy(line)
                .trim_end_matches(['\n', '\r'])
                .to_owned();
            self.lines.push((first + i as u64, true, text));
        }
        self.matches += 1;
        Ok(true)
    }

    fn context(&mut self, _s: &Searcher, ctx: &SinkContext<'_>) -> Result<bool, Self::Error> {
        let text = String::from_utf8_lossy(ctx.bytes())
            .trim_end_matches(['\n', '\r'])
            .to_owned();
        self.lines
            .push((ctx.line_number().unwrap_or(0), false, text));
        Ok(true)
    }

    fn context_break(&mut self, _s: &Searcher) -> Result<bool, Self::Error> {
        self.breaks.push(self.lines.len());
        Ok(true)
    }
}

fn number(input: &Value, key: &str) -> Option<usize> {
    input[key]
        .as_u64()
        .map(|n| usize::try_from(n).unwrap_or(usize::MAX))
}

impl GrepTool {
    fn grep(&self, input: &Value, cwd: &Path) -> CallOutput {
        let pattern = input["pattern"].as_str().unwrap_or_default();
        let root = match search_root(input["path"].as_str(), cwd) {
            Ok(root) => root,
            // A file path searches that file.
            Err(out) => match input["path"].as_str().map(|p| crate::read::resolve(p, cwd)) {
                Some(file) if file.is_file() => file,
                _ => return out,
            },
        };
        // C001-REQ-0454: an unknown type is refused before any file is opened.
        let mut types = ignore::types::TypesBuilder::new();
        types.add_defaults();
        if let Some(name) = input["type"].as_str() {
            let known = types.definitions().iter().any(|d| d.name() == name);
            if !known {
                return output(
                    format!("Invalid input for Grep: unknown file type {name}."),
                    Some(ToolErrorKind::InvalidInput),
                );
            }
            types.select(name);
        }
        let types = match types.build() {
            Ok(types) => types,
            Err(e) => {
                return output(
                    format!("Invalid input for Grep: {e}."),
                    Some(ToolErrorKind::InvalidInput),
                );
            }
        };
        let multiline = input["multiline"].as_bool() == Some(true);
        let matcher = match RegexMatcherBuilder::new()
            .case_insensitive(input["-i"].as_bool() == Some(true))
            .multi_line(true)
            .dot_matches_new_line(multiline)
            .line_terminator(if multiline { None } else { Some(b'\n') })
            // The regex engine's own compiled size limit (10 MiB), reported as its diagnostic.
            .size_limit(10 * (1 << 20))
            .dfa_size_limit(2 * (1 << 20))
            .build(pattern)
        {
            Ok(m) => m,
            Err(e) => {
                return output(
                    format!("Invalid pattern: {e}"),
                    Some(ToolErrorKind::InvalidPattern),
                );
            }
        };
        let mode = input["output_mode"]
            .as_str()
            .unwrap_or("files_with_matches");
        let context = number(input, "-C");
        let after = number(input, "-A").or(context).unwrap_or(0);
        let before = number(input, "-B").or(context).unwrap_or(0);
        let mut searcher = SearcherBuilder::new()
            .line_number(true)
            .multi_line(multiline)
            .binary_detection(BinaryDetection::quit(b'\0'))
            .after_context(if mode == "content" { after } else { 0 })
            .before_context(if mode == "content" { before } else { 0 })
            .build();
        let mut walk = ignore::WalkBuilder::new(&root);
        walk.standard_filters(false)
            .hidden(false)
            .parents(true)
            .ignore(false)
            .git_ignore(true)
            .git_exclude(true)
            .git_global(true)
            .require_git(false)
            .follow_links(false)
            .types(types)
            .filter_entry(|e| e.file_name() != ".git");
        if let Some(glob) = input["glob"].as_str() {
            let mut over = ignore::overrides::OverrideBuilder::new(&root);
            if let Err(e) = over.add(glob) {
                return output(
                    format!("Invalid pattern: {e}"),
                    Some(ToolErrorKind::InvalidPattern),
                );
            }
            match over.build() {
                Ok(over) => {
                    walk.overrides(over);
                }
                Err(e) => {
                    return output(
                        format!("Invalid pattern: {e}"),
                        Some(ToolErrorKind::InvalidPattern),
                    );
                }
            }
        }
        let mut found: Vec<(PathBuf, SystemTime, Collect)> = Vec::new();
        for entry in walk.build().flatten() {
            if !entry.file_type().is_some_and(|t| t.is_file()) {
                continue;
            }
            let path = entry.path().to_path_buf();
            if self.denied.as_ref().is_some_and(|denied| denied(&path)) {
                continue;
            }
            let mut sink = Collect {
                lines: Vec::new(),
                breaks: Vec::new(),
                matches: 0,
            };
            if searcher.search_path(&matcher, &path, &mut sink).is_err() || sink.matches == 0 {
                continue;
            }
            let modified = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            found.push((path, modified, sink));
        }
        if found.is_empty() {
            return output("No matches found.".to_owned(), None);
        }
        let (entries, total_line) = match mode {
            "content" => {
                found.sort_by(|a, b| a.0.cmp(&b.0));
                let mut entries = Vec::new();
                for (i, (path, _, sink)) in found.iter().enumerate() {
                    if i > 0 && (before > 0 || after > 0) {
                        entries.push("--".to_owned());
                    }
                    for (n, (line, is_match, text)) in sink.lines.iter().enumerate() {
                        if sink.breaks.contains(&n) && n > 0 {
                            entries.push("--".to_owned());
                        }
                        let sep = if *is_match { ':' } else { '-' };
                        entries.push(format!("{}{sep}{line}{sep}{text}", path.display()));
                    }
                }
                (entries, None)
            }
            "count" => {
                found.sort_by(|a, b| a.0.cmp(&b.0));
                let total: u64 = found.iter().map(|f| f.2.matches).sum();
                let entries = found
                    .iter()
                    .map(|(p, _, s)| format!("{}:{}", p.display(), s.matches))
                    .collect();
                (
                    entries,
                    Some(format!("Total: {total} matches in {} files", found.len())),
                )
            }
            _ => {
                found.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                (
                    found
                        .iter()
                        .map(|(p, _, _)| p.display().to_string())
                        .collect(),
                    None,
                )
            }
        };
        let skip = number(input, "offset").unwrap_or(0);
        if skip > 0 && skip >= entries.len() {
            return output(
                format!("No entries at this offset ({} entries).", entries.len()),
                None,
            );
        }
        let take = number(input, "head_limit")
            .filter(|n| *n > 0)
            .unwrap_or(usize::MAX);
        let mut text: String = entries
            .iter()
            .skip(skip)
            .take(take)
            .map(|e| format!("{e}\n"))
            .collect();
        if let Some(total) = total_line {
            text.push_str(&total);
        }
        output(text, None)
    }
}
