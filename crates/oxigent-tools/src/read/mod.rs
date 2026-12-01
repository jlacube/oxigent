//! The Read tool (C001-COMP-011; C001-T-055; C001-IF-012 §4, C001-IF-013).
//!
//! Relative paths resolve against the working directory (C001-REQ-0401). Text comes back as
//! `<n>\t<line>` lines numbered from 1 (C001-REQ-0402), from `offset` for `limit` lines
//! (C001-REQ-0403); an empty file and an offset past the end give notices (C001-REQ-0408,
//! C001-REQ-0409); a directory, a binary file (published extension list, or a NUL byte without a
//! UTF-16 byte-order mark) and a missing file give error results (C001-REQ-0410, C001-REQ-0411,
//! C001-REQ-0413). Content is UTF-16 when it starts with a byte-order mark, else UTF-8, invalid
//! sequences shown as U+FFFD (C001-REQ-0412). The file is read off the session task. The size
//! limits come with C001-T-056.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::seam::BoxFuture;
use oxigent_protocol::{ToolErrorKind, ToolResultContent};
use serde_json::{Value, json};

use crate::read_state::ReadState;

/// The binary-extension list (C001-REQ-0411), compared case-insensitively.
pub const BINARY_EXTENSIONS: &[&str] = &[
    // images
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "tif", "tiff", "heic", "heif", "avif", "psd",
    // documents
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "epub",
    // archives
    "zip", "tar", "gz", "tgz", "bz2", "xz", "zst", "7z", "rar", "jar", "war", "ear",
    // data
    "parquet", "avro", "orc", "feather", "arrow", "sqlite", "sqlite3", "db", "mdb", "pkl", "pickle",
    "npy", "npz", "h5", "hdf5", // binaries
    "exe", "dll", "so", "dylib", "o", "obj", "a", "lib", "class", "wasm", "pyc", "pyo", "bin",
    "dat", "iso", "dmg", "img", // media
    "mp3", "mp4", "m4a", "wav", "flac", "ogg", "opus", "mov", "avi", "mkv", "webm",
    // fonts
    "ttf", "otf", "woff", "woff2", "eot",
];

/// The tool's description for the model.
pub const DESCRIPTION: &str = "Reads a text file and returns its lines numbered from 1 as \
`<n>\\t<line>`. Relative paths resolve against the working directory. Use offset and limit to read \
part of a long file. Directories and binary files are refused; use Glob, or Bash with ls, file or \
xxd, for those.";

/// The tool's input schema (C001-IF-013).
#[must_use]
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "required": ["file_path"],
        "properties": {
            "file_path": {"type": "string", "minLength": 1},
            "offset": {"type": "integer", "minimum": 1},
            "limit": {"type": "integer", "minimum": 1},
            "allow_large": {"type": "boolean"}
        },
        "additionalProperties": false
    })
}

/// The token limit of one Read call without `allow_large` (C001-REQ-0404, C001-REQ-0406).
pub const TOKEN_LIMIT: u64 = 25_000;

/// The byte limit of a whole-file Read without `allow_large` (C001-REQ-0405).
pub const WHOLE_FILE_LIMIT: u64 = 262_144;

/// The remaining context window, in tokens, for `allow_large` (C001-REQ-0407; C001-IF-012 §3).
pub type Remaining = Arc<dyn Fn() -> u64 + Send + Sync>;

/// The token estimate of a text: `ceil(utf8_byte_len / 4)` (C001-IF-012 §3).
#[must_use]
pub fn estimate(text: &str) -> u64 {
    (text.len() as u64).div_ceil(4)
}

/// The Read tool of one session.
#[derive(Clone)]
pub struct ReadTool {
    state: Arc<ReadState>,
    remaining: Remaining,
}

impl std::fmt::Debug for ReadTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReadTool").finish_non_exhaustive()
    }
}

impl ReadTool {
    /// The tool, recording reads in `state` (shared with Write and Edit); `allow_large` reads
    /// are sized against the full token limit until [`ReadTool::with_remaining`] gives the
    /// context window.
    #[must_use]
    pub fn new(state: Arc<ReadState>) -> Self {
        Self {
            state,
            remaining: Arc::new(|| TOKEN_LIMIT),
        }
    }

    /// The tool, sizing `allow_large` reads against `remaining` (the context account, C001-T-026).
    #[must_use]
    pub fn with_remaining(mut self, remaining: Remaining) -> Self {
        self.remaining = remaining;
        self
    }
}

impl ToolHandler for ReadTool {
    fn name(&self) -> &str {
        "Read"
    }

    fn read_only(&self) -> bool {
        true
    }

    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let state = Arc::clone(&self.state);
        let remaining = (self.remaining)();
        Box::pin(async move {
            let out =
                tokio::task::spawn_blocking(move || read(&state, &input, &ctx.cwd, remaining))
                    .await
                    .map_err(|e| e.to_string())?;
            Ok(out)
        })
    }
}

fn output(text: String, error_kind: Option<ToolErrorKind>) -> CallOutput {
    CallOutput {
        content: vec![ToolResultContent::Text { text }],
        is_error: error_kind.is_some(),
        error_kind,
    }
}

/// The path a call names, relative paths resolved against `cwd` (C001-REQ-0401).
#[must_use]
pub fn resolve(file_path: &str, cwd: &Path) -> PathBuf {
    let path = PathBuf::from(file_path);
    if path.is_absolute() {
        path
    } else {
        cwd.join(path)
    }
}

/// One Read call; `remaining` is the context window left for an `allow_large` read.
#[must_use]
pub fn read(state: &ReadState, input: &Value, cwd: &Path, remaining: u64) -> CallOutput {
    let path = resolve(input["file_path"].as_str().unwrap_or_default(), cwd);
    let shown = path.display();
    let meta = match std::fs::metadata(&path) {
        Ok(meta) => meta,
        Err(_) => {
            return output(
                format!("{shown} does not exist."),
                Some(ToolErrorKind::NotFound),
            );
        }
    };
    if meta.is_dir() {
        return output(
            format!(
                "{shown} is a directory, not a file. List its files with the Glob tool, or with ls through the Bash tool."
            ),
            Some(ToolErrorKind::IsDirectory),
        );
    }
    if let Some(ext) = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .filter(|e| BINARY_EXTENSIONS.contains(&e.as_str()))
    {
        return binary(&path, &ext);
    }
    let ranged = !input["offset"].is_null() || !input["limit"].is_null();
    let allow_large = input["allow_large"].as_bool() == Some(true);
    // C001-REQ-0405: a whole-file read above 256 KB, refused before reading.
    if !ranged && !allow_large && meta.len() > WHOLE_FILE_LIMIT {
        return output(
            format!(
                "{shown} is {} bytes, above the 262144-byte limit for reading a whole file. Read it in ranges with offset and limit.",
                meta.len()
            ),
            Some(ToolErrorKind::TooLarge),
        );
    }
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) => {
            return output(
                format!("{shown} could not be read: {e}"),
                Some(ToolErrorKind::NotFound),
            );
        }
    };
    let Some(text) = decode(&bytes) else {
        return binary(&path, "contains NUL bytes");
    };
    if bytes.is_empty() {
        state.record(&path, &bytes, false);
        return output(format!("{shown} is empty."), None);
    }
    let lines: Vec<&str> = split_lines(&text);
    let total = lines.len();
    let offset = input["offset"]
        .as_u64()
        .map_or(1, |o| usize::try_from(o).unwrap_or(usize::MAX));
    if offset > total {
        return output(
            format!("{shown} has {total} lines; offset {offset} is past the end."),
            None,
        );
    }
    let limit = input["limit"]
        .as_u64()
        .map_or(usize::MAX, |l| usize::try_from(l).unwrap_or(usize::MAX));
    let end = offset.saturating_sub(1).saturating_add(limit).min(total);
    let numbered: Vec<String> = lines[offset - 1..end]
        .iter()
        .enumerate()
        .map(|(i, line)| format!("{}\t{line}\n", offset + i))
        .collect();
    let out: String = numbered.concat();
    let tokens = estimate(&out);
    if allow_large {
        // C001-REQ-0407, C001-REQ-0453: the remaining context replaces both limits.
        if tokens > remaining {
            return output(
                format!(
                    "{shown} (lines {offset}-{end}) is about {tokens} tokens, above the {remaining} tokens left in the context window. Read a smaller range with offset and limit."
                ),
                Some(ToolErrorKind::TooLarge),
            );
        }
    } else if tokens > TOKEN_LIMIT {
        if ranged {
            // C001-REQ-0404.
            return output(
                format!(
                    "Lines {offset}-{end} are about {tokens} tokens, above the 25000-token limit of one Read call. Read a smaller range with offset and limit."
                ),
                Some(ToolErrorKind::TooLarge),
            );
        }
        // C001-REQ-0406: the leading lines within the limit, then the partial-view notice.
        let mut kept = String::new();
        let mut count = 0;
        for line in &numbered {
            if ((kept.len() + line.len()) as u64).div_ceil(4) > TOKEN_LIMIT {
                break;
            }
            kept.push_str(line);
            count += 1;
        }
        kept.push_str(&format!(
            "[PARTIAL view: lines 1-{count} of {total}. Read more with offset and limit.]"
        ));
        state.record(&path, &bytes, true);
        return output(kept, None);
    }
    let partial = offset > 1 || end < total;
    state.record(&path, &bytes, partial);
    output(out, None)
}

fn binary(path: &Path, kind: &str) -> CallOutput {
    output(
        format!(
            "{} is a binary file ({kind}) and cannot be read as text. Inspect it through the Bash tool with file, xxd or a tool for its format.",
            path.display()
        ),
        Some(ToolErrorKind::BinaryFile),
    )
}

/// The text of `bytes` (C001-REQ-0412): UTF-16 after a byte-order mark, else UTF-8 with U+FFFD for
/// invalid sequences; `None` when a NUL byte marks a binary file.
#[must_use]
pub fn decode(bytes: &[u8]) -> Option<String> {
    let utf16 = |rest: &[u8], le: bool| {
        let units: Vec<u16> = rest
            .chunks(2)
            .map(|c| {
                let pair = [c[0], *c.get(1).unwrap_or(&0)];
                if le {
                    u16::from_le_bytes(pair)
                } else {
                    u16::from_be_bytes(pair)
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => Some(utf16(rest, true)),
        [0xFE, 0xFF, rest @ ..] => Some(utf16(rest, false)),
        _ if bytes.contains(&0) => None,
        _ => Some(String::from_utf8_lossy(bytes).into_owned()),
    }
}

/// The lines of `text`: split at `\n` (a `\r` before it removed), without an empty piece after a
/// final line feed.
#[must_use]
pub fn split_lines(text: &str) -> Vec<&str> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    body.split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect()
}
