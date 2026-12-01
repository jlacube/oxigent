//! Settings sources and the programmatic settings layer (C001-IF-001 §9; C001-T-032, C001-T-033).

use std::collections::BTreeMap;
use std::path::PathBuf;

use oxigent_core::settings::validate::{LayerSettings, validate};
use oxigent_protocol::{PermissionMode, PermissionRule};
use serde_json::{Map, Value};

use crate::error::{ConfigError, ConfigErrorKind, Error};

/// A settings source (C001-REQ-0801). Without the settings-sources option, or with an empty list,
/// no settings file is loaded (C001-REQ-0802).
///
/// | Source | File |
/// |---|---|
/// | `User` | `settings.json` in the storage directory (`~/.oxigent` by default) |
/// | `Project` | `.claude/settings.json` of the primary working directory |
/// | `Local` | `.claude/settings.local.json` of the primary working directory, and the saved-permission file of the project |
///
/// # Examples
///
/// ```
/// use oxigent::{Options, SettingSource};
///
/// let options = Options::builder()
///     .setting_sources([SettingSource::User, SettingSource::Project])
///     .build()?;
/// # Ok::<(), oxigent::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SettingSource {
    /// The user settings file.
    User,
    /// The shared project settings file.
    Project,
    /// The local project settings file and the saved permissions.
    Local,
}

impl SettingSource {
    pub(crate) fn runtime(self) -> oxigent_core::settings::sources::Source {
        use oxigent_core::settings::sources::Source;
        match self {
            Self::User => Source::User,
            Self::Project => Source::Project,
            Self::Local => Source::Local,
        }
    }
}

/// The programmatic settings layer (C001-REQ-0820): the keys of the settings files
/// (C001-IF-007). Invalid content fails the query when the options are built (C001-REQ-0821).
/// `Debug` redacts the `env` values and `api_key_helper`.
///
/// # Examples
///
/// ```
/// use oxigent::{Options, PermissionRule, Settings};
///
/// let mut settings = Settings::default();
/// settings.permissions.deny.push("Bash(rm *)".parse::<PermissionRule>()?);
/// let options = Options::builder().settings(settings).build()?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Settings {
    /// The `permissions` key.
    pub permissions: PermissionSettings,
    /// The `env` key.
    pub env: BTreeMap<String, String>,
    /// The `apiKeyHelper` key.
    pub api_key_helper: Option<String>,
    /// The `model` key.
    pub model: Option<String>,
    /// The `autoCompactWindow` key.
    pub auto_compact_window: Option<u64>,
}

impl std::fmt::Debug for Settings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let env: BTreeMap<&str, &str> = self
            .env
            .keys()
            .map(|k| (k.as_str(), "[redacted]"))
            .collect();
        f.debug_struct("Settings")
            .field("permissions", &self.permissions)
            .field("env", &env)
            .field(
                "api_key_helper",
                &self.api_key_helper.as_ref().map(|_| "[redacted]"),
            )
            .field("model", &self.model)
            .field("auto_compact_window", &self.auto_compact_window)
            .finish()
    }
}

/// The `permissions` key of the settings (C001-IF-007).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct PermissionSettings {
    /// Allow rules.
    pub allow: Vec<PermissionRule>,
    /// Ask rules.
    pub ask: Vec<PermissionRule>,
    /// Deny rules.
    pub deny: Vec<PermissionRule>,
    /// The default permission mode.
    pub default_mode: Option<PermissionMode>,
    /// Additional working directories; relative ones resolve against the primary working
    /// directory.
    pub additional_directories: Vec<PathBuf>,
    /// Deny reads outside the working directories (C001-REQ-0744).
    pub block_reads_outside_working_directories: Option<bool>,
    /// Deny writes outside the working directories (C001-REQ-0745).
    pub block_writes_outside_working_directories: Option<bool>,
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

impl Settings {
    /// Its JSON form (C001-IF-007), validated as a `settings_json` text is.
    pub(crate) fn to_json(&self) -> Value {
        let p = &self.permissions;
        let mut permissions = Map::new();
        for (key, rules) in [("allow", &p.allow), ("ask", &p.ask), ("deny", &p.deny)] {
            if !rules.is_empty() {
                let texts = rules.iter().map(|r| Value::String(r.to_string())).collect();
                permissions.insert(key.to_owned(), Value::Array(texts));
            }
        }
        if let Some(mode) = &p.default_mode {
            permissions.insert("defaultMode".to_owned(), Value::String(mode_text(mode)));
        }
        if !p.additional_directories.is_empty() {
            let dirs = p
                .additional_directories
                .iter()
                .map(|d| Value::String(d.to_string_lossy().into_owned()))
                .collect();
            permissions.insert("additionalDirectories".to_owned(), Value::Array(dirs));
        }
        let blocks = [
            (
                "blockReadsOutsideWorkingDirectories",
                p.block_reads_outside_working_directories,
            ),
            (
                "blockWritesOutsideWorkingDirectories",
                p.block_writes_outside_working_directories,
            ),
        ];
        for (key, flag) in blocks {
            if let Some(flag) = flag {
                permissions.insert(key.to_owned(), Value::Bool(flag));
            }
        }
        let mut root = Map::new();
        if !permissions.is_empty() {
            root.insert("permissions".to_owned(), Value::Object(permissions));
        }
        if !self.env.is_empty() {
            let env: Map<String, Value> = self
                .env
                .iter()
                .map(|(k, v)| (k.clone(), Value::String(v.clone())))
                .collect();
            root.insert("env".to_owned(), Value::Object(env));
        }
        if let Some(helper) = &self.api_key_helper {
            root.insert("apiKeyHelper".to_owned(), Value::String(helper.clone()));
        }
        if let Some(model) = &self.model {
            root.insert("model".to_owned(), Value::String(model.clone()));
        }
        if let Some(window) = self.auto_compact_window {
            root.insert("autoCompactWindow".to_owned(), Value::from(window));
        }
        Value::Object(root)
    }
}

/// The programmatic layer as given: typed settings or a JSON text; the last call wins.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Programmatic {
    Typed(Box<Settings>),
    Json(String),
}

/// Validates the programmatic layer strictly (C001-REQ-0821): text that is not JSON or an invalid
/// entry is `InvalidSettings` (ERR-CFG-012), a rule that does not parse `InvalidRule`
/// (ERR-CFG-011, C001-REQ-0725), `bypassPermissions` without the opt-in or as root
/// `BypassNotAllowed` (C001-REQ-0707, C001-REQ-0708).
pub(crate) fn validate_programmatic(
    given: &Programmatic,
    allow_bypass: bool,
) -> Result<LayerSettings, Error> {
    let config = |kind| Error::Config(ConfigError::new("settings", kind));
    let value = match given {
        Programmatic::Typed(settings) => settings.to_json(),
        Programmatic::Json(text) => serde_json::from_str(text).map_err(|e| {
            config(ConfigErrorKind::InvalidSettings {
                reason: format!("not valid JSON: {e}"),
            })
        })?,
    };
    let (layer, errors) = validate(&value);
    if let Some(error) = errors.into_iter().next() {
        let kind = match error.rule {
            Some(rule) => ConfigErrorKind::InvalidRule {
                rule,
                reason: error.reason,
            },
            None => ConfigErrorKind::InvalidSettings {
                reason: format!("{}: {}", error.key, error.reason),
            },
        };
        return Err(config(kind));
    }
    if let Some(mode) = &layer.default_mode
        && let Err(refusal) = oxigent_core::permission::mode::check_mode(
            mode,
            allow_bypass,
            oxigent_core::permission::root::running_as_root(),
        )
    {
        return Err(crate::client::mode_error(refusal));
    }
    Ok(layer)
}
