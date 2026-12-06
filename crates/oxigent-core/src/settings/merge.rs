//! The effective settings of a query (C001-REQ-0811 to C001-REQ-0814, C001-REQ-0822; C001-T-034).
//!
//! - **Scalar keys** come from the highest layer that sets them, in the order programmatic,
//!   saved-permission file, `.claude/settings.local.json`, `.claude/settings.json`, user file
//!   (C001-REQ-0811); `env` merges variable by variable in the same order. Dedicated options win
//!   over every layer; the caller applies them (C001-REQ-0812).
//! - **List keys** (`permissions.allow`, `.ask`, `.deny`, `.additionalDirectories`) combine the
//!   entries of every layer, each with its layer recorded for permission updates and the trust
//!   filter (C001-REQ-0813). A higher layer cannot cancel a lower layer's deny rule.
//! - **Honoured keys** only (C001-REQ-0814); validation already dropped every other key.
//! - **Trust** (C001-REQ-0822, C001-REQ-0823): the deny and ask rules of the project files apply
//!   at once; their sensitive keys (allow rules, additional directories, default mode, key helper,
//!   `env`) apply only while the folder is trusted, and are otherwise listed as withheld. The
//!   trust decision comes from C001-T-035; until then callers pass `trusted: false`.
//! - **Bypass** (C001-REQ-0709): `permissions.defaultMode` `bypassPermissions` from a project file
//!   or the saved-permission file, or from the user file without the opt-in, is ignored with
//!   warning `settings.bypass_ignored`.

use std::collections::BTreeMap;

use oxigent_protocol::{DiagnosticCode, DiagnosticLevel, PermissionMode, RuleBehavior};

use super::validate::LayerSettings;
use crate::diagnostics::Diagnostics;
use crate::permission::rules::Layer;

/// The layers in precedence order, highest first.
pub const PRECEDENCE: [Layer; 5] = [
    Layer::Programmatic,
    Layer::SavedPermissions,
    Layer::LocalSettings,
    Layer::ProjectSettings,
    Layer::UserSettings,
];

/// A sensitive key withheld from an untrusted project file (C001-REQ-0823).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withheld {
    /// The file's layer.
    pub layer: Layer,
    /// The key, as in the file: `permissions.allow`, `env`, …
    pub key: &'static str,
}

/// The merged settings.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EffectiveSettings {
    /// Every rule of every applied layer, with its layer and behavior, as written.
    pub rules: Vec<(Layer, RuleBehavior, String)>,
    /// Every additional directory, with its layer, as written.
    pub additional_directories: Vec<(Layer, String)>,
    /// The default mode and the layer it came from.
    pub default_mode: Option<(Layer, PermissionMode)>,
    /// `permissions.blockReadsOutsideWorkingDirectories`.
    pub block_reads: Option<bool>,
    /// `permissions.blockWritesOutsideWorkingDirectories`.
    pub block_writes: Option<bool>,
    /// `env`, merged per variable.
    pub env: BTreeMap<String, String>,
    /// `apiKeyHelper`.
    pub api_key_helper: Option<String>,
    /// `model`.
    pub model: Option<String>,
    /// `autoCompactWindow`.
    pub auto_compact_window: Option<u64>,
    /// The sensitive keys withheld from untrusted project files, in layer order.
    pub withheld: Vec<Withheld>,
}

fn is_project_file(layer: Layer) -> bool {
    matches!(layer, Layer::ProjectSettings | Layer::LocalSettings)
}

/// Merges `layers` (any order) into the effective settings.
#[must_use]
pub fn merge(
    layers: &[(Layer, LayerSettings)],
    trusted: bool,
    bypass_opt_in: bool,
    diagnostics: &Diagnostics,
) -> EffectiveSettings {
    let mut out = EffectiveSettings::default();
    let ordered: Vec<&(Layer, LayerSettings)> = PRECEDENCE
        .iter()
        .flat_map(|layer| layers.iter().filter(move |(l, _)| l == layer))
        .collect();
    for (layer, settings) in ordered {
        let layer = *layer;
        let withhold = is_project_file(layer) && !trusted;
        let mut withheld = |key: &'static str, present: bool| {
            if present {
                out.withheld.push(Withheld { layer, key });
            }
        };
        // Deny and ask rules apply at once (C001-REQ-0822).
        for (behavior, list) in [
            (RuleBehavior::Deny, &settings.deny),
            (RuleBehavior::Ask, &settings.ask),
        ] {
            out.rules
                .extend(list.iter().map(|r| (layer, behavior, r.clone())));
        }
        if withhold {
            withheld("permissions.allow", !settings.allow.is_empty());
            withheld(
                "permissions.additionalDirectories",
                !settings.additional_directories.is_empty(),
            );
            withheld("permissions.defaultMode", settings.default_mode.is_some());
            withheld("apiKeyHelper", settings.api_key_helper.is_some());
            withheld("env", !settings.env.is_empty());
        } else {
            out.rules.extend(
                settings
                    .allow
                    .iter()
                    .map(|r| (layer, RuleBehavior::Allow, r.clone())),
            );
            out.additional_directories.extend(
                settings
                    .additional_directories
                    .iter()
                    .map(|d| (layer, d.clone())),
            );
            if out.default_mode.is_none()
                && let Some(mode) = &settings.default_mode
            {
                let bypass = *mode == PermissionMode::BypassPermissions;
                let refused = bypass
                    && (matches!(
                        layer,
                        Layer::ProjectSettings | Layer::LocalSettings | Layer::SavedPermissions
                    ) || !bypass_opt_in);
                if refused {
                    diagnostics.emit(
                        DiagnosticLevel::Warning,
                        Some(DiagnosticCode::SettingsBypassIgnored),
                        format!("{layer:?}: defaultMode bypassPermissions ignored"),
                    );
                } else {
                    out.default_mode = Some((layer, mode.clone()));
                }
            }
            if out.api_key_helper.is_none() {
                out.api_key_helper.clone_from(&settings.api_key_helper);
            }
            // A higher layer already holding the variable wins, its name compared by the
            // session-environment rule (C001-T-136, CR-78).
            for (name, value) in &settings.env {
                if !out.env.keys().any(|k| super::env::same(k, name)) {
                    out.env.insert(name.clone(), value.clone());
                }
            }
        }
        if out.block_reads.is_none() {
            out.block_reads = settings.block_reads;
        }
        if out.block_writes.is_none() {
            out.block_writes = settings.block_writes;
        }
        if out.model.is_none() {
            out.model.clone_from(&settings.model);
        }
        if out.auto_compact_window.is_none() {
            out.auto_compact_window = settings.auto_compact_window;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env_layer(name: &str, value: &str) -> LayerSettings {
        LayerSettings {
            env: BTreeMap::from([(name.to_owned(), value.to_owned())]),
            ..LayerSettings::default()
        }
    }

    /// C001-T-136 (plan critic CR-78): a higher layer's `env` entry and a lower layer's entry
    /// whose name differs only in letter case are one variable on Windows.
    #[test]
    fn env_merge_of_names_that_differ_only_in_case() {
        let layers = [
            (Layer::UserSettings, env_layer("https_proxy", "A")),
            (Layer::LocalSettings, env_layer("HTTPS_PROXY", "B")),
        ];
        let merged = merge(&layers, true, false, &Diagnostics::disabled());
        let expected: Vec<(&str, &str)> = if cfg!(windows) {
            vec![("HTTPS_PROXY", "B")]
        } else {
            vec![("HTTPS_PROXY", "B"), ("https_proxy", "A")]
        };
        let got: Vec<(&str, &str)> = merged
            .env
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        assert_eq!(got, expected);
    }
}
