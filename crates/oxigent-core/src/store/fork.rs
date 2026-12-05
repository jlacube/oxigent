//! Forked sessions (C001-COMP-007; C001-IF-010 §1, §4 "Fork"; C001-T-070).
//!
//! At start the original transcript is read once, opened read-only and without its session lock
//! (C001-REQ-0924): its complete lines present at that moment are the records to copy, and the
//! original is never written (C001-REQ-0922). The fork's own transcript is created at the first
//! turn's setup, like that of every new session: a new `session_start` record carrying
//! `forked_from`, then the copied records with `session_id` rewritten (C001-REQ-0921). A setup
//! whose copy stays partial leaves the transcript in place; the next setup removes a cut final
//! line and appends only the records not yet copied (C001-IF-010 §1).

use std::fs::OpenOptions;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use oxigent_protocol::SessionId;
use serde_json::{Value, json};

use super::record;
use super::restore::{self, Restored};

/// The records a fork copies from its original.
#[derive(Debug, Clone)]
pub struct ForkSource {
    /// The original session.
    pub from: SessionId,
    /// The complete records of the original present when it was read, as written there.
    pub records: Vec<Value>,
    /// Records of the fork itself written after the copy at the same setup: the interrupted
    /// result of a call the original left without one (C001-REQ-0917).
    pub extra: Vec<Value>,
}

impl ForkSource {
    /// The records to write after the fork's `session_start` record, `session_id` rewritten to
    /// `session_id`: the copies, then the extra records.
    fn records_for(&self, session_id: SessionId) -> Vec<Value> {
        self.records
            .iter()
            .map(|r| {
                let mut r = r.clone();
                if let Some(object) = r.as_object_mut() {
                    object.insert("session_id".into(), json!(session_id.to_string()));
                }
                r
            })
            .chain(self.extra.iter().cloned())
            .collect()
    }

    /// The fork's `session_start` record: `forked_from` names the original and the number of its
    /// records copied (C001-IF-009).
    #[must_use]
    pub fn session_start(&self, session_id: SessionId, cwd: &str) -> Value {
        let mut start = record::session_start(session_id, cwd);
        if let Some(object) = start.as_object_mut() {
            object.insert(
                "forked_from".into(),
                json!({"session_id": self.from.to_string(), "records": self.records.len()}),
            );
        }
        start
    }
}

/// Reads the original transcript at `path` once, read-only and without its lock: the state it
/// restores and the records a fork of `from` copies, both from the same bytes.
///
/// # Errors
///
/// As [`restore::read_blocking`].
pub fn read_blocking(path: &Path, from: SessionId) -> io::Result<(Restored, ForkSource)> {
    let bytes = std::fs::read(path)?;
    let restored = restore::parse(&bytes)?;
    Ok((
        restored,
        ForkSource {
            from,
            records: complete_records(&bytes)?,
            extra: Vec::new(),
        },
    ))
}

/// The complete lines of `bytes` as records; a final line without `\n` is skipped.
fn complete_records(bytes: &[u8]) -> io::Result<Vec<Value>> {
    let Some(end) = bytes.iter().rposition(|b| *b == b'\n') else {
        return Ok(Vec::new());
    };
    bytes[..end]
        .split(|b| *b == b'\n')
        .enumerate()
        .map(|(number, line)| {
            serde_json::from_slice::<Value>(line)
                .ok()
                .filter(Value::is_object)
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("line {} is no transcript record", number + 1),
                    )
                })
        })
        .collect()
}

/// Completes the copy into the fork's transcript at `path`, which holds its `session_start`
/// record and a prefix of the records to copy: a cut final line is removed, then only the
/// records not yet written are appended, each with one write and a flush (C001-IF-009,
/// C001-IF-010 §1).
///
/// # Errors
///
/// The I/O error of the read or of the first failed write; the records after it are not written.
pub fn complete_copy_blocking(
    path: &Path,
    session_id: SessionId,
    source: &ForkSource,
) -> io::Result<()> {
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let kept = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
    if kept < bytes.len() {
        file.set_len(kept as u64)?;
    }
    // The first complete line is the fork's `session_start` record; the copied records follow.
    let lines = bytes[..kept].iter().filter(|b| **b == b'\n').count();
    let written = lines.saturating_sub(1);
    file.seek(SeekFrom::End(0))?;
    for record in source.records_for(session_id).iter().skip(written) {
        file.write_all(&record::line(record))?;
        file.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)] // test code (C001-T-018)
    use super::*;

    #[test]
    fn a_cut_final_line_is_not_copied() {
        let bytes = b"{\"kind\":\"a\"}\n{\"kind\":\"b\"}\n{\"kind\":";
        let records = complete_records(bytes).unwrap();
        assert_eq!(records.len(), 2);
        assert!(complete_records(b"{\"kind\":").unwrap().is_empty());
        assert!(complete_records(b"[1]\n").is_err());
    }

    #[test]
    fn copies_carry_the_new_session_id() {
        let from = SessionId::new_random();
        let to = SessionId::new_random();
        let source = ForkSource {
            from,
            records: vec![json!({"kind": "message", "session_id": from.to_string()})],
            extra: vec![json!({"kind": "message", "session_id": to.to_string()})],
        };
        let records = source.records_for(to);
        assert_eq!(records.len(), 2);
        assert!(records.iter().all(|r| r["session_id"] == to.to_string()));
        let start = source.session_start(to, "/w");
        assert_eq!(start["forked_from"]["records"], 1);
        assert_eq!(start["forked_from"]["session_id"], from.to_string());
    }
}
