//! Saving permission updates (C001-REQ-0759, C001-REQ-0760, C001-REQ-0764; C001-T-046).
//!
//! `Project` and `Local` updates go to the saved-permission file of the primary working
//! directory (`projects/<key>/permissions.json` in the storage directory), `User` updates to the
//! user settings file. Each save is a read-modify-write under the file's update lock, replaced
//! atomically with owner-only modes (C001-IF-010 §5, §6); keys the update does not touch stay as
//! they are. A file that is not valid JSON is left alone: the save fails, and the caller keeps the
//! update in the session with a warning (C001-REQ-0763). Nothing is written under `.claude`.

use std::io;
use std::path::{Path, PathBuf};

use oxigent_protocol::{
    PermissionMode, PermissionUpdate, PermissionUpdateKind, RuleBehavior, UpdateDestination,
};
use serde_json::{Map, Value};

use crate::store::atomic::{UPDATE_LOCK_TIMEOUT, update_blocking};
use crate::store::key::project_dir_blocking;

/// The file a file destination saves to, `None` for `Session`. Creates the project directory of
/// the saved-permission file (a write, C001-IF-010 §1).
///
/// # Errors
///
/// An I/O error creating the project directory.
pub fn target_file(
    destination: UpdateDestination,
    storage: &Path,
    canonical_cwd: &str,
) -> io::Result<Option<PathBuf>> {
    match destination {
        UpdateDestination::Session => Ok(None),
        UpdateDestination::User => Ok(Some(storage.join("settings.json"))),
        _ => Ok(Some(
            project_dir_blocking(storage, canonical_cwd)?.join("permissions.json"),
        )),
    }
}

/// Saves `update` to `file`, under its update lock (blocking).
///
/// # Errors
///
/// [`io::ErrorKind::TimedOut`] when the lock stays held for 5 s; invalid JSON in the file; any
/// I/O error. On error the file is unchanged.
pub fn save(file: &Path, update: &PermissionUpdate) -> io::Result<()> {
    save_with(file, update, UPDATE_LOCK_TIMEOUT)
}

/// [`save`] with another lock timeout.
///
/// # Errors
///
/// As [`save`].
pub fn save_with(
    file: &Path,
    update: &PermissionUpdate,
    timeout: std::time::Duration,
) -> io::Result<()> {
    let update = update.clone();
    update_blocking(file, timeout, move |current| {
        let mut root = match current {
            None => Map::new(),
            Some(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                Ok(Value::Object(map)) => map,
                Ok(_) => return Err(io::Error::other("the settings are not a JSON object")),
                Err(e) => return Err(io::Error::other(format!("not valid JSON: {e}"))),
            },
        };
        edit(&mut root, &update);
        serde_json::to_vec_pretty(&Value::Object(root)).map_err(io::Error::other)
    })
}

fn behavior_key(behavior: RuleBehavior) -> &'static str {
    match behavior {
        RuleBehavior::Allow => "allow",
        RuleBehavior::Ask => "ask",
        _ => "deny",
    }
}

fn mode_text(mode: &PermissionMode) -> String {
    match mode {
        PermissionMode::Default => "default".to_owned(),
        PermissionMode::AcceptEdits => "acceptEdits".to_owned(),
        PermissionMode::DontAsk => "dontAsk".to_owned(),
        PermissionMode::BypassPermissions => "bypassPermissions".to_owned(),
        PermissionMode::Other(other) => other.clone(),
        other => format!("{other:?}"),
    }
}

/// The list `key` of the `permissions` object, created when missing.
fn list<'a>(root: &'a mut Map<String, Value>, key: &str) -> &'a mut Vec<Value> {
    let permissions = root
        .entry("permissions")
        .or_insert_with(|| Value::Object(Map::new()));
    if !permissions.is_object() {
        *permissions = Value::Object(Map::new());
    }
    let Value::Object(permissions) = permissions else {
        unreachable!("made an object above")
    };
    let entry = permissions
        .entry(key.to_owned())
        .or_insert_with(|| Value::Array(Vec::new()));
    if !entry.is_array() {
        *entry = Value::Array(Vec::new());
    }
    match entry {
        Value::Array(items) => items,
        _ => unreachable!("made an array above"),
    }
}

/// Whether the stored rule text names the same rule as `text` (parsed equality, C001-IF-011 §10).
fn same_rule(stored: &Value, text: &str) -> bool {
    let Some(stored) = stored.as_str() else {
        return false;
    };
    match (
        stored.parse::<oxigent_protocol::PermissionRule>(),
        text.parse::<oxigent_protocol::PermissionRule>(),
    ) {
        (Ok(a), Ok(b)) => a == b,
        _ => stored.trim() == text.trim(),
    }
}

fn edit(root: &mut Map<String, Value>, update: &PermissionUpdate) {
    match &update.kind {
        PermissionUpdateKind::AddRules { behavior, rules } => {
            let items = list(root, behavior_key(*behavior));
            for rule in rules {
                let text = rule.to_string();
                if !items.iter().any(|v| same_rule(v, &text)) {
                    items.push(Value::String(text));
                }
            }
        }
        PermissionUpdateKind::ReplaceRules { behavior, rules } => {
            let items = list(root, behavior_key(*behavior));
            *items = rules.iter().map(|r| Value::String(r.to_string())).collect();
        }
        PermissionUpdateKind::RemoveRules { behavior, rules } => {
            let texts: Vec<String> = rules.iter().map(ToString::to_string).collect();
            list(root, behavior_key(*behavior)).retain(|v| !texts.iter().any(|t| same_rule(v, t)));
        }
        PermissionUpdateKind::AddDirectories { directories } => {
            let items = list(root, "additionalDirectories");
            for dir in directories {
                let text = dir.to_string_lossy().into_owned();
                if !items.iter().any(|v| v.as_str() == Some(text.as_str())) {
                    items.push(Value::String(text));
                }
            }
        }
        PermissionUpdateKind::RemoveDirectories { directories } => {
            let texts: Vec<String> = directories
                .iter()
                .map(|d| d.to_string_lossy().into_owned())
                .collect();
            list(root, "additionalDirectories")
                .retain(|v| !v.as_str().is_some_and(|s| texts.iter().any(|t| t == s)));
        }
        PermissionUpdateKind::SetMode { mode } => {
            let permissions = root
                .entry("permissions")
                .or_insert_with(|| Value::Object(Map::new()));
            if !permissions.is_object() {
                *permissions = Value::Object(Map::new());
            }
            if let Value::Object(p) = permissions {
                p.insert("defaultMode".to_owned(), Value::String(mode_text(mode)));
            }
        }
        _ => {}
    }
}
