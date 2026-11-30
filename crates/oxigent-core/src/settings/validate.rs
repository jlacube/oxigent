//! Validation of a settings layer against C001-IF-007 (`settings.schema.json`; C001-T-033).
//!
//! Each known key is checked on its own; rule lists and directory lists element by element, the
//! `env` object variable by variable. An invalid entry is dropped and reported with its key, never
//! its value: a file skips it with warning `settings.invalid_entry` (C001-REQ-0817), the
//! programmatic layer fails the query (C001-REQ-0821). Unknown keys are ignored without a warning.
//! A file that is not valid JSON is skipped as a whole with warning `settings.invalid_file`
//! (C001-REQ-0818). Nothing here panics on any input (C001-NFR-009).
//!
//! Rule texts are kept as written once they parse or are ignored by the checks of C001-IF-011
//! §2 and §3: the rule set adds them and emits the ignore warnings (`permissions::rules`).

use std::collections::BTreeMap;
use std::path::Path;

use oxigent_protocol::{DiagnosticCode, DiagnosticLevel, PermissionMode, RuleBehavior};
use serde_json::Value;

use super::load::{Content, Loaded};
use crate::diagnostics::Diagnostics;
use crate::permission::rules::parse_rule;

/// The smallest `autoCompactWindow` (C001-REQ-1016).
pub const MIN_AUTO_COMPACT_WINDOW: u64 = 100_000;

/// The honoured keys of one layer, valid entries only.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayerSettings {
    /// `permissions.allow`, as written.
    pub allow: Vec<String>,
    /// `permissions.ask`, as written.
    pub ask: Vec<String>,
    /// `permissions.deny`, as written.
    pub deny: Vec<String>,
    /// `permissions.defaultMode`.
    pub default_mode: Option<PermissionMode>,
    /// `permissions.additionalDirectories`, as written.
    pub additional_directories: Vec<String>,
    /// `permissions.blockReadsOutsideWorkingDirectories`.
    pub block_reads: Option<bool>,
    /// `permissions.blockWritesOutsideWorkingDirectories`.
    pub block_writes: Option<bool>,
    /// `env`.
    pub env: BTreeMap<String, String>,
    /// `apiKeyHelper`.
    pub api_key_helper: Option<String>,
    /// `model`.
    pub model: Option<String>,
    /// `autoCompactWindow`.
    pub auto_compact_window: Option<u64>,
}

/// An entry that failed validation: its key and why, never its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidEntry {
    /// The key, dotted: `permissions.deny`, `env.NAME`, `model`.
    pub key: String,
    /// Why it is invalid.
    pub reason: String,
    /// A rule that does not parse, as written: for the typed error of the programmatic layer
    /// (ERR-CFG-011) only; warnings name the key, never the value.
    pub rule: Option<String>,
}

fn invalid(key: impl Into<String>, reason: impl Into<String>) -> InvalidEntry {
    InvalidEntry {
        key: key.into(),
        reason: reason.into(),
        rule: None,
    }
}

/// Validates one layer's JSON: the valid entries and the invalid ones.
#[must_use]
pub fn validate(value: &Value) -> (LayerSettings, Vec<InvalidEntry>) {
    let mut layer = LayerSettings::default();
    let mut errors = Vec::new();
    let Some(root) = value.as_object() else {
        errors.push(invalid("(root)", "the settings are not a JSON object"));
        return (layer, errors);
    };
    if let Some(permissions) = root.get("permissions") {
        match permissions.as_object() {
            Some(p) => permission_keys(p, &mut layer, &mut errors),
            None => errors.push(invalid("permissions", "not an object")),
        }
    }
    if let Some(env) = root.get("env") {
        match env.as_object() {
            Some(vars) => {
                for (name, value) in vars {
                    let valid_name =
                        !name.is_empty() && !name.contains('=') && !name.contains('\0');
                    match value.as_str() {
                        Some(text) if valid_name => {
                            layer.env.insert(name.clone(), text.to_owned());
                        }
                        Some(_) => errors.push(invalid(
                            format!("env.{}", name.replace('\0', "\\0")),
                            "not a valid variable name",
                        )),
                        None => errors.push(invalid(format!("env.{name}"), "not a string")),
                    }
                }
            }
            None => errors.push(invalid("env", "not an object")),
        }
    }
    if let Some(helper) = root.get("apiKeyHelper") {
        match helper.as_str() {
            Some(text) if !text.is_empty() => layer.api_key_helper = Some(text.to_owned()),
            _ => errors.push(invalid("apiKeyHelper", "not a non-empty string")),
        }
    }
    if let Some(model) = root.get("model") {
        match model.as_str() {
            Some(text) if !text.is_empty() => layer.model = Some(text.to_owned()),
            _ => errors.push(invalid("model", "not a non-empty string")),
        }
    }
    if let Some(window) = root.get("autoCompactWindow") {
        match window.as_u64() {
            Some(n) if n >= MIN_AUTO_COMPACT_WINDOW => layer.auto_compact_window = Some(n),
            None if !window.is_i64() => errors.push(invalid("autoCompactWindow", "not an integer")),
            _ => errors.push(invalid(
                "autoCompactWindow",
                format!("below the minimum {MIN_AUTO_COMPACT_WINDOW}"),
            )),
        }
    }
    (layer, errors)
}

fn permission_keys(
    p: &serde_json::Map<String, Value>,
    layer: &mut LayerSettings,
    errors: &mut Vec<InvalidEntry>,
) {
    for (key, behavior) in [
        ("allow", RuleBehavior::Allow),
        ("ask", RuleBehavior::Ask),
        ("deny", RuleBehavior::Deny),
    ] {
        let Some(list) = p.get(key) else { continue };
        let name = format!("permissions.{key}");
        let Some(items) = list.as_array() else {
            errors.push(invalid(&name, "not an array"));
            continue;
        };
        let target = match behavior {
            RuleBehavior::Allow => &mut layer.allow,
            RuleBehavior::Ask => &mut layer.ask,
            _ => &mut layer.deny,
        };
        for item in items {
            match item.as_str() {
                Some(text) => match parse_rule(behavior, text) {
                    Ok(_) => target.push(text.to_owned()),
                    Err(e) => errors.push(InvalidEntry {
                        key: name.clone(),
                        reason: format!("invalid rule: {}", e.reason),
                        rule: Some(text.to_owned()),
                    }),
                },
                None => errors.push(invalid(&name, "an entry is not a string")),
            }
        }
    }
    if let Some(mode) = p.get("defaultMode") {
        let parsed = mode.as_str().and_then(|text| match text {
            "default" => Some(PermissionMode::Default),
            "acceptEdits" => Some(PermissionMode::AcceptEdits),
            "dontAsk" => Some(PermissionMode::DontAsk),
            "bypassPermissions" => Some(PermissionMode::BypassPermissions),
            _ => None,
        });
        match parsed {
            Some(mode) => layer.default_mode = Some(mode),
            None => errors.push(invalid(
                "permissions.defaultMode",
                "not one of default, acceptEdits, dontAsk, bypassPermissions",
            )),
        }
    }
    if let Some(dirs) = p.get("additionalDirectories") {
        match dirs.as_array() {
            Some(items) => {
                for item in items {
                    match item.as_str() {
                        Some(text) if !text.is_empty() => {
                            layer.additional_directories.push(text.to_owned())
                        }
                        _ => errors.push(invalid(
                            "permissions.additionalDirectories",
                            "an entry is not a non-empty string",
                        )),
                    }
                }
            }
            None => errors.push(invalid("permissions.additionalDirectories", "not an array")),
        }
    }
    for (key, slot) in [
        (
            "blockReadsOutsideWorkingDirectories",
            &mut layer.block_reads,
        ),
        (
            "blockWritesOutsideWorkingDirectories",
            &mut layer.block_writes,
        ),
    ] {
        if let Some(value) = p.get(key) {
            match value.as_bool() {
                Some(flag) => *slot = Some(flag),
                None => errors.push(invalid(format!("permissions.{key}"), "not a boolean")),
            }
        }
    }
}

/// The typed layer of a loaded file: a missing file is empty without a warning (C001-REQ-0809);
/// a file that is not valid JSON is empty with warning `settings.invalid_file` (C001-REQ-0818);
/// each invalid entry is skipped with warning `settings.invalid_entry` (C001-REQ-0817).
#[must_use]
pub fn file_layer(loaded: &Loaded, diagnostics: &Diagnostics) -> LayerSettings {
    match &loaded.content {
        Content::Missing => LayerSettings::default(),
        Content::Invalid(_) => {
            warn_invalid_file(&loaded.path, diagnostics);
            LayerSettings::default()
        }
        Content::Json(value) => {
            let (layer, errors) = validate(value);
            for error in errors {
                diagnostics.emit(
                    DiagnosticLevel::Warning,
                    Some(DiagnosticCode::SettingsInvalidEntry),
                    format!(
                        "{}: skipped {}: {}",
                        loaded.path.display(),
                        error.key,
                        error.reason
                    ),
                );
            }
            layer
        }
    }
}

/// The warning of a settings file that is not valid JSON, naming the file only.
pub fn warn_invalid_file(path: &Path, diagnostics: &Diagnostics) {
    diagnostics.emit(
        DiagnosticLevel::Warning,
        Some(DiagnosticCode::SettingsInvalidFile),
        format!("{}: not valid JSON, skipped", path.display()),
    );
}
