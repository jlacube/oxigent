//! Workspace trust (C001-REQ-0825 to C001-REQ-0832; C001-IF-008; C001-T-035).
//!
//! The trust of the primary working directory is decided in this order: the trust option; the
//! trust record (`trust.json` in the storage directory), looked up by canonical path; the trust
//! handler, called only when a loaded project file holds a sensitive key. Nothing decides: not
//! trusted (C001-REQ-0831). A handler error or panic: not trusted, with a warning
//! (C001-REQ-0832). Only a "trust and remember" answer is written; a refusal never is
//! (C001-REQ-0826, Q-trustno-01). Trust is never read from a file inside the project
//! (C001-REQ-0827): this module reads the storage directory only.

use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::settings::validate::LayerSettings;
use crate::store::atomic::{UPDATE_LOCK_TIMEOUT, update_blocking};

/// The sensitive keys, in the order of C001-REQ-0823.
pub const SENSITIVE_KEYS: [&str; 5] = [
    "permissions.allow",
    "permissions.defaultMode",
    "permissions.additionalDirectories",
    "env",
    "apiKeyHelper",
];

/// The sensitive keys present in the loaded project files, each once, in the order of
/// C001-REQ-0823 (C001-REQ-0830). Pass only the files of selected sources.
#[must_use]
pub fn sensitive_keys(files: &[&LayerSettings]) -> Vec<&'static str> {
    SENSITIVE_KEYS
        .into_iter()
        .filter(|key| {
            files.iter().any(|f| match *key {
                "permissions.allow" => !f.allow.is_empty(),
                "permissions.defaultMode" => f.default_mode.is_some(),
                "permissions.additionalDirectories" => !f.additional_directories.is_empty(),
                "env" => !f.env.is_empty(),
                _ => f.api_key_helper.is_some(),
            })
        })
        .collect()
}

/// The path of the trust record in `storage`.
#[must_use]
pub fn record_path(storage: &Path) -> std::path::PathBuf {
    storage.join("trust.json")
}

/// The trusted paths of a record's JSON; `None` when it does not follow C001-IF-008.
fn entries(value: &Value) -> Option<Vec<String>> {
    let object = value.as_object()?;
    if object.get("version")?.as_u64()? != 1
        || object.keys().any(|k| k != "version" && k != "entries")
    {
        return None;
    }
    object
        .get("entries")?
        .as_array()?
        .iter()
        .map(|entry| {
            let entry = entry.as_object()?;
            entry.get("trusted_at")?.as_str()?;
            let path = entry.get("path")?.as_str()?;
            (!path.is_empty()).then(|| path.to_owned())
        })
        .collect()
}

/// What reading the trust record gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordRead {
    /// The trusted paths (none when the file does not exist).
    Paths(Vec<String>),
    /// The file exists but does not follow C001-IF-008: treated as empty, with a warning.
    Invalid,
}

/// Reads the trust record of `storage` (blocking).
#[must_use]
pub fn read_record(storage: &Path) -> RecordRead {
    match std::fs::read(record_path(storage)) {
        Ok(bytes) => match serde_json::from_slice::<Value>(&bytes)
            .ok()
            .as_ref()
            .and_then(entries)
        {
            Some(paths) => RecordRead::Paths(paths),
            None => RecordRead::Invalid,
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => RecordRead::Paths(Vec::new()),
        Err(_) => RecordRead::Invalid,
    }
}

/// Adds `canonical` to the trust record of `storage`, at most once, atomically with owner-only
/// modes (C001-REQ-0826, C001-IF-010 §6). An invalid record is replaced.
///
/// # Errors
///
/// Any I/O error of the update; the caller warns and keeps the decision for the query.
pub fn remember(storage: &Path, canonical: &str) -> io::Result<()> {
    let canonical = canonical.to_owned();
    let now = rfc3339_utc(SystemTime::now());
    update_blocking(&record_path(storage), UPDATE_LOCK_TIMEOUT, move |current| {
        let mut list: Vec<Value> = current
            .as_deref()
            .and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok())
            .filter(|v| entries(v).is_some())
            .and_then(|v| v["entries"].as_array().cloned())
            .unwrap_or_default();
        if !list.iter().any(|e| e["path"] == canonical.as_str()) {
            list.push(json!({"path": canonical, "trusted_at": now}));
        }
        serde_json::to_vec_pretty(&json!({"version": 1, "entries": list})).map_err(io::Error::other)
    })
}

/// Runs the trust handler with the sensitive keys and returns its answer.
pub type AskHandler<'a> = &'a mut dyn FnMut(&[&'static str]) -> HandlerAnswer;

/// The handler's answer, as the decision uses it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandlerAnswer {
    /// Trust for this query.
    TrustOnce,
    /// Trust and remember.
    TrustAndRemember,
    /// Do not trust.
    DoNotTrust,
    /// The handler failed or panicked, with the text.
    Failed(String),
}

/// How the trust was decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decided {
    /// By the trust option.
    Option,
    /// By the trust record.
    Record,
    /// By the handler's answer.
    Handler(HandlerAnswer),
    /// Nothing decided (C001-REQ-0831).
    Undecided,
}

/// The decision: trusted or not, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// Whether the folder is trusted for this query.
    pub trusted: bool,
    /// How it was decided.
    pub by: Decided,
}

/// Decides trust in the order option, record, handler. `ask` runs the handler with the sensitive
/// keys and is called only when no option and no record decide, `keys` is not empty and a
/// handler exists (`ask` is `None` without one).
pub fn decide(
    option: Option<bool>,
    recorded: bool,
    keys: &[&'static str],
    ask: Option<AskHandler<'_>>,
) -> Decision {
    if let Some(trusted) = option {
        return Decision {
            trusted,
            by: Decided::Option,
        };
    }
    if recorded {
        return Decision {
            trusted: true,
            by: Decided::Record,
        };
    }
    match ask {
        Some(ask) if !keys.is_empty() => {
            let answer = ask(keys);
            let trusted = matches!(
                answer,
                HandlerAnswer::TrustOnce | HandlerAnswer::TrustAndRemember
            );
            Decision {
                trusted,
                by: Decided::Handler(answer),
            }
        }
        _ => Decision {
            trusted: false,
            by: Decided::Undecided,
        },
    }
}

/// `time` as RFC 3339 in UTC with whole seconds, e.g. `2026-11-30T21:16:20Z`.
#[must_use]
pub fn rfc3339_utc(time: SystemTime) -> String {
    let secs = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rest) = (secs / 86_400, secs % 86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn trust_rfc3339_dates() {
        assert_eq!(rfc3339_utc(UNIX_EPOCH), "1970-01-01T00:00:00Z");
        assert_eq!(
            rfc3339_utc(UNIX_EPOCH + Duration::from_secs(951_782_400)),
            "2000-02-29T00:00:00Z"
        );
        assert_eq!(
            rfc3339_utc(UNIX_EPOCH + Duration::from_secs(1_798_668_980)),
            "2026-12-30T22:16:20Z"
        );
    }
}
