//! The `session-files` helper of `60-test-plan.md` (C001-T-140): writes C001-IF-009 transcripts
//! where the session store looks for them, for the CAP-09 scenarios ("the test writes the
//! transcript of S1 for `<dir>`") and the CAP-12 ones ("the app's session storage holds session S1
//! … for `<dir>`", the storage directory being `<home>/.oxigent`). C001-T-141 to C001-T-144 reuse it.
//!
//! A transcript is a `session_start` record for the canonical working directory, then the given
//! records, each one line ending with `\n`; an optional cut final line (no `\n`) and an optional
//! whole-second modification time follow. The project directory, its `project.json` and the
//! `sessions/` directory are created through the store's own layout code (C001-IF-010 §2, §3), so a
//! written transcript is found by the same lookups as a real one.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use oxigent_core::store::key;
use oxigent_protocol::SessionId;
use serde_json::{Value, json};

/// The timestamp every record of a written transcript carries.
const TS: &str = "2026-12-03T10:00:00Z";

/// A record of `kind` for `id` with the fields of `fields` (an object) added.
///
/// # Panics
///
/// When `fields` is no JSON object.
#[must_use]
pub fn record(kind: &str, id: SessionId, fields: Value) -> Value {
    let mut record = json!({"v": 1, "kind": kind, "ts": TS, "session_id": id.to_string()});
    for (k, v) in fields.as_object().expect("record fields are an object") {
        record[k] = v.clone();
    }
    record
}

/// The `session_start` record of `id` for the canonical working directory `cwd`.
#[must_use]
pub fn session_start(id: SessionId, cwd: &str) -> Value {
    record(
        "session_start",
        id,
        json!({"oxigent_version": "0.1.0", "cwd": cwd}),
    )
}

/// A `message` record of `role` and `origin` holding `content` (an array of content blocks).
#[must_use]
pub fn message(id: SessionId, role: &str, origin: &str, content: Value) -> Value {
    let mut fields = json!({"uuid": SessionId::new_random().to_string(), "role": role,
        "origin": origin, "content": content});
    if role == "assistant" {
        fields["api_message_id"] = json!("msg_session_files");
        fields["model"] = json!("claude-opus-5-5");
        fields["stop_reason"] = json!("end_turn");
        fields["usage"] = json!({"input_tokens": 1, "output_tokens": 1});
    }
    record("message", id, fields)
}

/// One text block.
#[must_use]
pub fn text(t: &str) -> Value {
    json!({"type": "text", "text": t})
}

/// One image block (a 1-pixel PNG).
#[must_use]
pub fn image() -> Value {
    json!({"type": "image", "source": {"type": "base64", "media_type": "image/png",
        "data": "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="}})
}

/// One `tool_use` block.
#[must_use]
pub fn tool_use(name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": format!("toolu_{}", SessionId::new_random().to_string().replace('-', "")),
        "name": name, "input": input})
}

/// A prompt record holding the single text block `t`.
#[must_use]
pub fn prompt(id: SessionId, t: &str) -> Value {
    message(id, "user", "prompt", json!([text(t)]))
}

/// A user record of `origin` (`context`, `tool_results`, `interrupted`) holding the text `t`.
#[must_use]
pub fn user(id: SessionId, origin: &str, t: &str) -> Value {
    message(id, "user", origin, json!([text(t)]))
}

/// A response record holding the single text block `t`.
#[must_use]
pub fn response(id: SessionId, t: &str) -> Value {
    message(id, "assistant", "response", json!([text(t)]))
}

/// The exchange `P<k>`/`R<k>`: a prompt record and a response record.
#[must_use]
pub fn exchange(id: SessionId, k: usize) -> [Value; 2] {
    [prompt(id, &format!("P{k}")), response(id, &format!("R{k}"))]
}

/// The exchanges `P1`/`R1` to `P<n>`/`R<n>`.
#[must_use]
pub fn exchanges(id: SessionId, n: usize) -> Vec<Value> {
    (1..=n).flat_map(|k| exchange(id, k)).collect()
}

/// One transcript line: the record's JSON text and `\n`.
#[must_use]
pub fn line(record: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(record).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

/// The canonical form of the working directory `cwd`, as the store keys it.
///
/// # Panics
///
/// When `cwd` does not exist.
#[must_use]
pub fn canonical(cwd: &Path) -> String {
    key::canonical_path(cwd).expect("the working directory exists")
}

/// The `sessions/` directory of `cwd` under `storage`, created with its project directory and
/// `project.json` when missing.
///
/// # Panics
///
/// When a directory or `project.json` cannot be created.
#[must_use]
pub fn sessions_dir(storage: &Path, cwd: &Path) -> PathBuf {
    let project =
        key::project_dir_blocking(storage, &canonical(cwd)).expect("create the project directory");
    let sessions = project.join("sessions");
    std::fs::create_dir_all(&sessions).expect("create the sessions directory");
    sessions
}

/// Writes `bytes` as the file `name` of the `sessions/` directory of `cwd`; returns its path.
///
/// # Panics
///
/// When the file cannot be written.
pub fn write_file(storage: &Path, cwd: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = sessions_dir(storage, cwd).join(name);
    std::fs::write(&path, bytes).expect("write the session file");
    path
}

/// Writes the transcript of `id` for `cwd`: its `session_start` record, then `body`; returns its
/// path.
pub fn write_transcript(storage: &Path, cwd: &Path, id: SessionId, body: &[Value]) -> PathBuf {
    Transcript::new(id, body.to_vec()).write(storage, cwd)
}

/// A transcript to write, with its options.
#[derive(Debug, Clone)]
pub struct Transcript {
    id: SessionId,
    body: Vec<Value>,
    cut: Option<Vec<u8>>,
    modified: Option<SystemTime>,
}

impl Transcript {
    /// The transcript of `id` with the records `body` after its `session_start` record.
    #[must_use]
    pub fn new(id: SessionId, body: Vec<Value>) -> Self {
        Self {
            id,
            body,
            cut: None,
            modified: None,
        }
    }

    /// Ends the file with `record` cut before its line feed (a write a kill cut short).
    #[must_use]
    pub fn cut(mut self, record: &Value) -> Self {
        let mut bytes = line(record);
        bytes.pop();
        self.cut = Some(bytes);
        self
    }

    /// Sets the file's modification time.
    #[must_use]
    pub fn modified(mut self, at: SystemTime) -> Self {
        self.modified = Some(at);
        self
    }

    /// Writes the transcript for `cwd` under `storage`; returns its path.
    ///
    /// # Panics
    ///
    /// When the file cannot be written or its modification time set.
    pub fn write(&self, storage: &Path, cwd: &Path) -> PathBuf {
        let mut bytes = line(&session_start(self.id, &canonical(cwd)));
        for record in &self.body {
            bytes.extend(line(record));
        }
        if let Some(cut) = &self.cut {
            bytes.extend(cut);
        }
        let path = write_file(storage, cwd, &format!("{}.jsonl", self.id), &bytes);
        if let Some(at) = self.modified {
            set_modified(&path, at);
        }
        path
    }
}

/// Sets the modification time of `path` (the standard library's `File::set_modified`).
///
/// # Panics
///
/// When the file cannot be opened or its time set.
pub fn set_modified(path: &Path, at: SystemTime) {
    std::fs::File::options()
        .write(true)
        .open(path)
        .and_then(|file| file.set_modified(at))
        .expect("set the modification time");
}

/// One entry of a file-tree snapshot (C001-TS-0970, C001-TS-1366): access times are not kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntry {
    /// The path.
    pub path: PathBuf,
    /// `"dir"`, `"file"` or `"other"`.
    pub kind: &'static str,
    /// The length from the metadata.
    pub size: u64,
    /// The bytes of a file; `None` for a directory.
    pub content: Option<Vec<u8>>,
    /// The modification time.
    pub modified: Option<SystemTime>,
    /// The file mode on Linux and macOS; `None` on Windows.
    pub mode: Option<u32>,
}

/// Every file and directory under `root` (itself included), sorted by path: kind, size, content,
/// modification time and, on Linux and macOS, file mode (C001-T-141, critic CR-129). Symbolic
/// links are not followed.
///
/// # Panics
///
/// When an entry cannot be read.
#[must_use]
pub fn snapshot(root: &Path) -> Vec<TreeEntry> {
    let mut entries = Vec::new();
    collect(root, &mut entries);
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    entries
}

fn collect(path: &Path, entries: &mut Vec<TreeEntry>) {
    let meta = std::fs::symlink_metadata(path).expect("read the metadata");
    let kind = if meta.is_dir() {
        "dir"
    } else if meta.is_file() {
        "file"
    } else {
        "other"
    };
    #[cfg(unix)]
    let mode = Some(std::os::unix::fs::PermissionsExt::mode(&meta.permissions()));
    #[cfg(not(unix))]
    let mode = None;
    entries.push(TreeEntry {
        path: path.to_path_buf(),
        kind,
        size: meta.len(),
        content: meta
            .is_file()
            .then(|| std::fs::read(path).expect("read the file")),
        modified: meta.modified().ok(),
        mode,
    });
    if meta.is_dir() {
        for entry in std::fs::read_dir(path)
            .expect("list the directory")
            .flatten()
        {
            collect(&entry.path(), entries);
        }
    }
}

/// The instant `year-month-day hour:minute:second` UTC, in whole seconds.
///
/// # Panics
///
/// When the date is before 1970.
#[must_use]
pub fn utc(year: i64, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> SystemTime {
    // Days from the civil date (Howard Hinnant's algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = i64::from((month + 9) % 12);
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + i64::from(hour * 3600 + minute * 60 + second);
    UNIX_EPOCH + Duration::from_secs(u64::try_from(secs).expect("a date after 1970"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use oxigent_core::store::lookup::{self, Found};

    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "oxigent-session-files-{name}-{}",
            SessionId::new_random()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn session_files_a_written_transcript_is_found_by_the_store_lookups() {
        let root = temp("found");
        let (storage, cwd) = (root.join("store"), root.join("proj"));
        std::fs::create_dir_all(&cwd).unwrap();
        let id = SessionId::new_random();
        let at = utc(2026, 12, 3, 9, 30, 0);
        let path = Transcript::new(id, exchanges(id, 2))
            .cut(&prompt(id, "P3"))
            .modified(at)
            .write(&storage, &cwd);
        let canonical = canonical(&cwd);
        for found in [
            lookup::by_id_blocking(&storage, &canonical, id),
            lookup::latest_blocking(&storage, &canonical),
        ] {
            match found {
                Some(Found::Transcript(found)) => {
                    assert_eq!(found.session_id, id);
                    assert_eq!(found.path, path);
                    assert_eq!(found.cwd, canonical);
                }
                other => panic!("{other:?}"),
            }
        }
        assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), at);
        let bytes = std::fs::read(&path).unwrap();
        assert!(!bytes.ends_with(b"\n"), "the cut line has no line feed");
        let complete = bytes.iter().filter(|b| **b == b'\n').count();
        assert_eq!(complete, 5, "session_start and two exchanges");
        // Read back with its exchanges; the cut prompt is no exchange (C001-IF-009).
        let read = oxigent_core::store::reading::exchanges(&bytes).unwrap();
        let prompts: Vec<&str> = read.iter().map(|e| e.prompt.as_str()).collect();
        let replies: Vec<Option<&str>> = read.iter().map(|e| e.reply.as_deref()).collect();
        assert_eq!(prompts, ["P1", "P2"]);
        assert_eq!(replies, [Some("R1"), Some("R2")]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn session_files_utc_matches_known_instants() {
        assert_eq!(utc(1970, 1, 1, 0, 0, 0), UNIX_EPOCH);
        assert_eq!(
            utc(2026, 12, 3, 9, 30, 0),
            UNIX_EPOCH + Duration::from_secs(1_796_290_200)
        );
    }
}
