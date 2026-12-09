//! Reading sessions without opening them (C001-T-140; C001-IF-001 §10, C001-IF-010 §4 "Listing"
//! and "Exchanges"): the exchanges of a transcript and the listing of a working directory's
//! sessions. Files are opened for reading only; nothing is created, no lock is taken or tested.
//!
//! Reading rules (C001-IF-009): a final line without `\n` and records of an unknown kind are
//! skipped. Any other invalid line, or a read error, makes the transcript **unreadable**. A record
//! of a known kind is valid when it carries the fields this reader and a resume rely on: `v` 1, a
//! string `session_id`, and per kind the fields below.
//!
//! Exchanges (C001-IF-010 §4): each `message` record of origin `prompt` starts one; it holds that
//! record and the `message` records after it, up to the next prompt record. Records before the
//! first prompt belong to none. Every record counts, those before the last compaction and the
//! records a fork copied included.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use oxigent_protocol::SessionId;
use serde_json::Value;

use super::lookup::{self, Judged};

/// One exchange of a transcript.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadExchange {
    /// The prompt: the text blocks of the starting record joined by a line feed, images left out.
    pub prompt: String,
    /// The `tool_use` blocks of the exchange's response records, in order: name and input.
    pub tool_calls: Vec<(String, Value)>,
    /// The text of the exchange's last response record, its text blocks concatenated; `None`
    /// without a response record or when the last one holds no text block.
    pub reply: Option<String>,
}

/// The record kinds of C001-IF-009 format version 1.
const KNOWN_KINDS: [&str; 5] = [
    "session_start",
    "system_prompt",
    "message",
    "compaction",
    "turn_end",
];

/// The message origins of C001-IF-009.
const ORIGINS: [&str; 5] = [
    "prompt",
    "context",
    "tool_results",
    "interrupted",
    "response",
];

/// Why the complete line `line` (1-based `number`) is invalid; `None` when it is a valid record
/// or a record of an unknown kind (skipped).
fn invalid(number: usize, record: Option<&Value>) -> Option<String> {
    let bad = |what: &str| Some(format!("line {number} {what}"));
    let Some(record) = record.filter(|r| r.is_object()) else {
        return bad("is no JSON object");
    };
    let Some(kind) = record["kind"].as_str() else {
        return bad("has no record kind");
    };
    if !KNOWN_KINDS.contains(&kind) {
        return None;
    }
    if record["v"] != 1 || !record["session_id"].is_string() {
        return bad(&format!(
            "is a {kind} record without version 1 or session ID"
        ));
    }
    let ok = match kind {
        "session_start" => record["cwd"].is_string(),
        "system_prompt" => record["text"].is_string(),
        "compaction" => record["summary"].is_string(),
        "turn_end" => record["cwd"].is_string(),
        _ => {
            matches!(record["role"].as_str(), Some("user" | "assistant"))
                && record["origin"]
                    .as_str()
                    .is_some_and(|o| ORIGINS.contains(&o))
                && record["content"]
                    .as_array()
                    .is_some_and(|blocks| blocks.iter().all(|b| b["type"].is_string()))
        }
    };
    if ok {
        None
    } else {
        bad(&format!("is an invalid {kind} record"))
    }
}

/// The text blocks of `content`.
fn texts(content: &Value) -> impl Iterator<Item = &str> {
    content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|b| b["type"] == "text")
        .filter_map(|b| b["text"].as_str())
}

/// The exchanges of a transcript's bytes.
///
/// # Errors
///
/// The reason the transcript is unreadable: its first invalid complete line.
pub fn exchanges(bytes: &[u8]) -> Result<Vec<ReadExchange>, String> {
    let mut out: Vec<ReadExchange> = Vec::new();
    // Without a line feed there is no complete line, only a cut one.
    let Some(end) = bytes.iter().rposition(|b| *b == b'\n') else {
        return Ok(out);
    };
    let complete = &bytes[..end];
    for (index, line) in complete.split(|b| *b == b'\n').enumerate() {
        let record = serde_json::from_slice::<Value>(line).ok();
        if let Some(reason) = invalid(index + 1, record.as_ref()) {
            return Err(reason);
        }
        let Some(record) = record.filter(|r| r["kind"] == "message") else {
            continue;
        };
        match record["origin"].as_str() {
            Some("prompt") => out.push(ReadExchange {
                prompt: texts(&record["content"]).collect::<Vec<_>>().join("\n"),
                tool_calls: Vec::new(),
                reply: None,
            }),
            Some("response") => {
                if let Some(current) = out.last_mut() {
                    for block in record["content"].as_array().into_iter().flatten() {
                        if block["type"] == "tool_use" {
                            current.tool_calls.push((
                                block["name"].as_str().unwrap_or_default().to_owned(),
                                block["input"].clone(),
                            ));
                        }
                    }
                    let text: Vec<&str> = texts(&record["content"]).collect();
                    current.reply = (!text.is_empty()).then(|| text.concat());
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// The exchanges of the transcript at `path`.
///
/// # Errors
///
/// The reason the transcript is unreadable: the read error or its first invalid line.
pub fn exchanges_blocking(path: &Path) -> Result<Vec<ReadExchange>, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    exchanges(&bytes)
}

/// One transcript of a listing.
#[derive(Debug, Clone, PartialEq)]
pub enum Listed {
    /// A readable transcript and its values.
    Entry {
        /// The session ID (the file name without `.jsonl`).
        session_id: SessionId,
        /// The modification time of the file.
        modified: SystemTime,
        /// The number of exchanges.
        turns: u64,
        /// The prompt of the first exchange; empty without one.
        first_prompt: String,
    },
    /// An unreadable transcript, left out of the list (ERR-DIAG-016).
    Unreadable {
        /// The file.
        path: PathBuf,
        /// Why it is unreadable.
        reason: String,
    },
}

/// The transcripts of the canonical working directory `canonical` under `storage`, in the
/// continue order (latest modification time first, the larger file name first for equal times):
/// the candidates of a continue (`lookup::candidates_blocking`), each judged and read. A file that
/// is no transcript is no entry; an I/O failure of the search is no match.
#[must_use]
pub fn list_blocking(storage: &Path, canonical: &str) -> Vec<Listed> {
    lookup::candidates_blocking(storage, canonical)
        .into_iter()
        .filter_map(|candidate| match lookup::judge(&candidate.path) {
            Judged::NotTranscript => None,
            Judged::Unreadable(e) => Some(Listed::Unreadable {
                path: candidate.path,
                reason: e.to_string(),
            }),
            Judged::Transcript(_) => Some(match exchanges_blocking(&candidate.path) {
                Ok(read) => Listed::Entry {
                    session_id: candidate.session_id,
                    modified: candidate.modified,
                    turns: read.len() as u64,
                    first_prompt: read.first().map(|e| e.prompt.clone()).unwrap_or_default(),
                },
                Err(reason) => Listed::Unreadable {
                    path: candidate.path,
                    reason,
                },
            }),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use serde_json::json;

    use super::*;

    const ID: &str = "11111111-1111-4111-8111-111111111111";

    fn record(kind: &str, fields: Value) -> Value {
        let mut r = json!({"v": 1, "kind": kind, "ts": "2026-12-03T10:00:00Z", "session_id": ID});
        for (k, v) in fields.as_object().unwrap() {
            r[k] = v.clone();
        }
        r
    }

    fn message(role: &str, origin: &str, content: Value) -> Value {
        record(
            "message",
            json!({"uuid": ID, "role": role, "origin": origin, "content": content}),
        )
    }

    fn text(t: &str) -> Value {
        json!({"type": "text", "text": t})
    }

    fn prompt(t: &str) -> Value {
        message("user", "prompt", json!([text(t)]))
    }

    fn response(content: Value) -> Value {
        message("assistant", "response", content)
    }

    fn bytes(records: &[Value]) -> Vec<u8> {
        let mut out = Vec::new();
        for r in std::iter::once(&record("session_start", json!({"cwd": "/w"}))).chain(records) {
            out.extend(serde_json::to_vec(r).unwrap());
            out.push(b'\n');
        }
        out
    }

    fn read(records: &[Value]) -> Vec<ReadExchange> {
        exchanges(&bytes(records)).unwrap()
    }

    #[test]
    fn records_before_the_first_prompt_belong_to_no_exchange() {
        let got = read(&[
            message("user", "context", json!([text("CTX")])),
            response(json!([text("early")])),
            prompt("P1"),
            response(json!([text("R1")])),
        ]);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].prompt, "P1");
        assert_eq!(got[0].reply.as_deref(), Some("R1"));
    }

    #[test]
    fn a_prompt_with_images_only_has_an_empty_prompt() {
        let image = json!({"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "AA"}});
        let got = read(&[
            message("user", "prompt", json!([text("A"), image, text("B")])),
            message("user", "prompt", json!([image])),
        ]);
        assert_eq!(got[0].prompt, "A\nB");
        assert_eq!(got[1].prompt, "");
    }

    #[test]
    fn a_response_without_text_leaves_no_reply_and_its_calls_count() {
        let got = read(&[
            prompt("P1"),
            response(
                json!([text("first"), {"type": "tool_use", "id": "t1", "name": "Read", "input": {"file_path": "a"}}]),
            ),
            message(
                "user",
                "tool_results",
                json!([{"type": "tool_result", "tool_use_id": "t1", "content": "x"}]),
            ),
            response(
                json!([{"type": "tool_use", "id": "t2", "name": "Bash", "input": {"command": "ls"}}]),
            ),
        ]);
        assert_eq!(
            got[0].tool_calls,
            [
                ("Read".to_owned(), json!({"file_path": "a"})),
                ("Bash".to_owned(), json!({"command": "ls"}))
            ]
        );
        assert_eq!(got[0].reply, None, "the last response holds no text");
    }

    #[test]
    fn interrupted_and_context_records_are_in_no_field() {
        let got = read(&[
            prompt("P1"),
            message("user", "context", json!([text("CONTEXT")])),
            response(json!([text("Done"), text(".")])),
            message("user", "interrupted", json!([text("INTERRUPTED")])),
        ]);
        assert_eq!(got[0].reply.as_deref(), Some("Done."));
        let all = format!("{got:?}");
        assert!(
            !all.contains("CONTEXT") && !all.contains("INTERRUPTED"),
            "{all}"
        );
    }

    #[test]
    fn a_compaction_record_between_exchanges_changes_nothing() {
        let got = read(&[
            prompt("P1"),
            response(json!([text("R1")])),
            record(
                "compaction",
                json!({"summary": "SUMMARY", "trigger": "auto"}),
            ),
            prompt("P2"),
            response(json!([text("R2")])),
        ]);
        let prompts: Vec<&str> = got.iter().map(|e| e.prompt.as_str()).collect();
        assert_eq!(prompts, ["P1", "P2"]);
        assert!(!format!("{got:?}").contains("SUMMARY"));
    }

    #[test]
    fn a_forks_copied_records_count_as_its_own() {
        // A fork: its own session_start (with forked_from), then the copied lines with the
        // session ID rewritten, then its own exchange (C001-IF-010 §4 "Fork").
        let mut fork = bytes(&[]);
        for r in [prompt("P1"), response(json!([text("R1")])), prompt("P2")] {
            fork.extend(serde_json::to_vec(&r).unwrap());
            fork.push(b'\n');
        }
        let got = exchanges(&fork).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[1].reply, None);
    }

    #[test]
    fn unknown_kinds_and_a_cut_final_line_are_skipped() {
        let mut b = bytes(&[
            prompt("P1"),
            json!({"v": 1, "kind": "future_kind"}),
            response(json!([text("R1")])),
        ]);
        b.extend(serde_json::to_vec(&prompt("P2")).unwrap());
        let got = exchanges(&b).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].reply.as_deref(), Some("R1"));
    }

    #[test]
    fn a_complete_invalid_line_makes_the_transcript_unreadable() {
        let mut b = bytes(&[prompt("P1")]);
        b.extend(b"not json\n");
        let reason = exchanges(&b).unwrap_err();
        assert!(reason.contains("line 3"), "{reason}");
    }

    #[test]
    fn a_prompt_record_whose_content_is_a_number_makes_it_unreadable() {
        let reason =
            exchanges(&bytes(&[prompt("P1"), message("user", "prompt", json!(5))])).unwrap_err();
        assert!(
            reason.contains("line 3") && reason.contains("message"),
            "{reason}"
        );
    }

    #[test]
    fn a_read_error_makes_it_unreadable() {
        let missing = std::env::temp_dir().join(format!("oxigent-reading-missing-{ID}.jsonl"));
        assert!(!exchanges_blocking(&missing).unwrap_err().is_empty());
    }

    /// Path, length, content and modification time of one entry.
    type Entry = (PathBuf, u64, Option<Vec<u8>>, Option<SystemTime>);

    /// Every entry under `dir`, sorted by path.
    fn tree(dir: &Path) -> Vec<Entry> {
        let mut out = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(path) = stack.pop() {
            let meta = fs::metadata(&path).unwrap();
            if meta.is_dir() {
                stack.extend(fs::read_dir(&path).unwrap().flatten().map(|e| e.path()));
            }
            let content = meta.is_file().then(|| fs::read(&path).unwrap());
            out.push((path, meta.len(), content, meta.modified().ok()));
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    // C001-T-141: the reader opens files for reading only; no outcome changes the tree (no
    // directory created, no lock file created or opened for writing, no cut line repaired).
    #[test]
    fn no_outcome_changes_the_directory_tree() {
        let root =
            std::env::temp_dir().join(format!("oxigent-reading-tree-{}", SessionId::new_random()));
        let proj = root.join("proj");
        fs::create_dir_all(&proj).unwrap();
        let storage = root.join("store");
        let canonical = crate::store::key::canonical_path(&proj).unwrap();
        let sessions = crate::store::key::project_dir_blocking(&storage, &canonical)
            .unwrap()
            .join("sessions");
        fs::create_dir_all(&sessions).unwrap();
        let write = |name: &str, bytes: &[u8]| fs::write(sessions.join(name), bytes).unwrap();
        let readable = SessionId::new_random();
        write(
            &format!("{readable}.jsonl"),
            &bytes(&[prompt("P1"), response(json!([text("R1")]))]),
        );
        write(&format!("{readable}.lock"), b"");
        let cut = SessionId::new_random();
        let mut cut_bytes = bytes(&[prompt("P1")]);
        cut_bytes.extend(br#"{"v": 1, "kind": "message""#);
        write(&format!("{cut}.jsonl"), &cut_bytes);
        let unreadable = SessionId::new_random();
        let mut bad = bytes(&[]);
        bad.extend(b"not json\n");
        write(&format!("{unreadable}.jsonl"), &bad);
        write(&format!("{}.jsonl", SessionId::new_random()), b"");
        let before = tree(&root);
        let listed = list_blocking(&storage, &canonical);
        assert_eq!(listed.len(), 3, "{listed:?}");
        for id in [readable, cut, unreadable] {
            let _ = exchanges_blocking(&sessions.join(format!("{id}.jsonl")));
        }
        // A storage directory that does not exist stays absent.
        assert!(list_blocking(&root.join("absent"), &canonical).is_empty());
        assert_eq!(tree(&root), before);
        assert!(!root.join("absent").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_empty_file_and_no_exchange_give_no_exchange() {
        assert!(exchanges(b"").unwrap().is_empty());
        assert!(read(&[record("system_prompt", json!({"text": "S"}))]).is_empty());
    }
}
