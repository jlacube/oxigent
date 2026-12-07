//! Reading sessions without opening them (C001-T-140; C001-IF-001 §10 "Reading sessions without
//! opening them", C001-IF-010 §4 "Listing" and "Exchanges"; Q-sessionhelpers-01).
//!
//! Both functions only read: they create no file or directory, take or test no lock, send no
//! model request and need no credential. The store reads run on a blocking thread, as the other
//! store reads of the facade do.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::store::{self, lookup, reading};
use oxigent_protocol::{DiagnosticCode, DiagnosticLevel, SessionId};

use crate::diagnostics::into_runtime_sink;
use crate::error::{ConfigError, ConfigErrorKind, Error};
use crate::options::Options;

/// One entry of [`list_sessions`].
///
/// # Examples
///
/// ```no_run
/// # async fn run() -> Result<(), oxigent::Error> {
/// let options = oxigent::Options::builder().cwd("/work/proj").build()?;
/// for entry in oxigent::list_sessions(&options).await? {
///     println!("{} {} turns: {}", entry.session_id, entry.turns, entry.first_prompt);
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SessionSummary {
    /// The session ID (the transcript's file name without `.jsonl`).
    pub session_id: SessionId,
    /// Modification time of the transcript file.
    pub modified: SystemTime,
    /// Number of exchanges.
    pub turns: u64,
    /// Whole prompt of the first exchange; empty when the transcript holds no exchange.
    pub first_prompt: String,
}

/// One exchange of a transcript: a user prompt, the tool calls and the final reply text recorded
/// after it and before the next user prompt.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Exchange {
    /// Text of the prompt record that starts the exchange.
    pub prompt: String,
    /// Each tool call of the exchange's responses, in order.
    pub tool_calls: Vec<RecordedToolCall>,
    /// Text of the exchange's last response; `None` when it has no text or there is no response.
    pub reply: Option<String>,
}

/// A tool call as a transcript records it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RecordedToolCall {
    /// The tool's name.
    pub name: String,
    /// The tool's input.
    pub input: serde_json::Value,
}

/// The storage directory as a session start resolves it (C001-IF-010 §1): never created here.
fn storage(options: &Options) -> Result<PathBuf, Error> {
    let o = &options.inner;
    store::dir::resolve(o.storage_dir.as_deref()).map_err(|source| Error::Storage {
        path: o
            .storage_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("~/.oxigent")),
        source,
    })
}

/// The canonical primary working directory captured at `build()` (C001-IF-010 §3): ERR-CFG-004
/// when it no longer exists or is not a directory (C001-REQ-0944).
fn canonical_cwd(options: &Options) -> Result<String, Error> {
    let cwd = &options.inner.cwd;
    let missing = || {
        Error::Config(ConfigError::new(
            "cwd",
            ConfigErrorKind::DirectoryNotFound { path: cwd.clone() },
        ))
    };
    if !cwd.is_dir() {
        return Err(missing());
    }
    store::key::canonical_path(cwd).map_err(|_| missing())
}

/// Runs `f` on a blocking thread; a panic there is passed on unchanged.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    match tokio::task::spawn_blocking(f).await {
        Ok(value) => value,
        Err(e) => std::panic::resume_unwind(e.into_panic()),
    }
}

/// The sessions of the primary working directory, newest first (C001-IF-010 §4 "Listing").
/// Reads only: creates no file or directory, takes or tests no lock, sends no model request and
/// needs no credential. An unreadable transcript is left out with the warning diagnostic
/// `session.transcript_unreadable` (ERR-DIAG-016). Uses the `cwd`, `storage_dir`, `diagnostics`
/// and `diagnostics_level` options; every other option is ignored.
///
/// # Errors
///
/// - [`Error::Config`], option `cwd`, `DirectoryNotFound` (ERR-CFG-004): the working directory
///   captured at `build()` no longer exists or is not a directory.
/// - [`Error::Storage`] (ERR-STO-001): no `storage_dir` option and no home directory.
///
/// A storage, project or `sessions/` directory that does not exist gives an empty list.
pub async fn list_sessions(options: &Options) -> Result<Vec<SessionSummary>, Error> {
    let storage = storage(options)?;
    let canonical = canonical_cwd(options)?;
    let listed = blocking(move || reading::list_blocking(&storage, &canonical)).await;
    let diagnostics = match &options.inner.diagnostics {
        Some(sink) => Diagnostics::new(
            into_runtime_sink(Arc::clone(sink)),
            options.inner.diagnostics_level,
        ),
        None => Diagnostics::disabled(),
    };
    let mut entries = Vec::new();
    for item in listed {
        match item {
            reading::Listed::Entry {
                session_id,
                modified,
                turns,
                first_prompt,
            } => entries.push(SessionSummary {
                session_id,
                modified,
                turns,
                first_prompt,
            }),
            reading::Listed::Unreadable { path, reason } => diagnostics.emit(
                DiagnosticLevel::Warning,
                Some(DiagnosticCode::SessionTranscriptUnreadable),
                format!(
                    "transcript {} is unreadable, left out of the list: {reason}",
                    path.display()
                ),
            ),
        }
    }
    Ok(entries)
}

/// The last `limit` exchanges of the session's transcript, oldest first; all of them when there
/// are fewer, none when `limit` is 0 (C001-IF-010 §4 "Exchanges"). Reads only, like
/// [`list_sessions`]; uses the `cwd` option for the search order and the `storage_dir` option.
///
/// # Errors
///
/// - [`Error::Config`], option `cwd`, `DirectoryNotFound` (ERR-CFG-004): the working directory
///   captured at `build()` no longer exists or is not a directory.
/// - [`Error::Storage`] (ERR-STO-001): no `storage_dir` option and no home directory.
/// - [`Error::SessionNotFound`] (ERR-SES-001): no project holds a transcript of `session_id`.
/// - [`Error::TranscriptUnreadable`] (ERR-SES-004): the transcript cannot be read, or holds an
///   invalid line other than a cut last line or a record of an unknown kind.
pub async fn recent_exchanges(
    options: &Options,
    session_id: &SessionId,
    limit: usize,
) -> Result<Vec<Exchange>, Error> {
    let storage = storage(options)?;
    let canonical = canonical_cwd(options)?;
    let id = *session_id;
    let read = blocking(
        move || match lookup::by_id_blocking(&storage, &canonical, id) {
            None => Err(Error::SessionNotFound {
                session_id: id.to_string(),
            }),
            Some(lookup::Found::Unreadable { path, source }) => Err(Error::TranscriptUnreadable {
                path,
                reason: source.to_string(),
            }),
            Some(lookup::Found::Transcript(found)) => reading::exchanges_blocking(&found.path)
                .map_err(|reason| Error::TranscriptUnreadable {
                    path: found.path,
                    reason,
                }),
        },
    )
    .await?;
    let skip = read.len().saturating_sub(limit);
    Ok(read
        .into_iter()
        .skip(skip)
        .map(|e| Exchange {
            prompt: e.prompt,
            tool_calls: e
                .tool_calls
                .into_iter()
                .map(|(name, input)| RecordedToolCall { name, input })
                .collect(),
            reply: e.reply,
        })
        .collect())
}
