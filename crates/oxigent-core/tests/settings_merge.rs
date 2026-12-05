//! C001-T-034, module level: every precedence and list case of the merge (C001-REQ-0811 to
//! C001-REQ-0814), the trust split of the project files (C001-REQ-0822, C001-REQ-0823), the
//! bypass rule (C001-REQ-0709), the session environment over an unchanged host
//! (C001-REQ-0815, C001-REQ-0816) and permission outcomes of merged rules through the engine with
//! the built-in tool names (C001-TS-0815). The scenarios that start a query run in
//! `crates/oxigent/tests/settings_merge.rs`; C001-T-036 adds C001-TS-0814, C001-TS-0828 and
//! C001-TS-0847.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use oxigent_core::diagnostics::{Diagnostics, Sink};
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, Outcome, PermissionEngine};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::secret::Secret;
use oxigent_core::settings::env::{host, overlay};
use oxigent_core::settings::merge::{Withheld, merge};
use oxigent_core::settings::validate::{LayerSettings, validate};
use oxigent_protocol::{Diagnostic, DiagnosticLevel, PermissionMode, RuleBehavior};
use serde_json::{Value, json};

fn layer(value: Value) -> LayerSettings {
    let (layer, errors) = validate(&value);
    assert!(errors.is_empty(), "{errors:?}");
    layer
}

fn quiet() -> Diagnostics {
    Diagnostics::disabled()
}

#[test]
fn settings_merge_scalar_precedence_ts_0812_module_level() {
    let all = [
        (Layer::UserSettings, layer(json!({"model": "m-user"}))),
        (Layer::ProjectSettings, layer(json!({"model": "m-project"}))),
        (Layer::LocalSettings, layer(json!({"model": "m-local"}))),
        (Layer::SavedPermissions, layer(json!({"model": "m-saved"}))),
        (Layer::Programmatic, layer(json!({"model": "m-prog"}))),
    ];
    for (n, expected) in [
        (1, "m-user"),
        (2, "m-project"),
        (3, "m-local"),
        (4, "m-saved"),
        (5, "m-prog"),
    ] {
        // The input order does not matter: precedence decides.
        let mut layers = all[..n].to_vec();
        layers.reverse();
        assert_eq!(
            merge(&layers, false, false, &quiet()).model.as_deref(),
            Some(expected)
        );
    }
    let windows = [
        (
            Layer::UserSettings,
            layer(
                json!({"autoCompactWindow": 200_000, "permissions": {"blockReadsOutsideWorkingDirectories": true}}),
            ),
        ),
        (
            Layer::ProjectSettings,
            layer(
                json!({"autoCompactWindow": 150_000, "permissions": {"blockReadsOutsideWorkingDirectories": false}}),
            ),
        ),
    ];
    let merged = merge(&windows, false, false, &quiet());
    assert_eq!(merged.auto_compact_window, Some(150_000));
    assert_eq!(
        merged.block_reads,
        Some(false),
        "not sensitive: applies untrusted too"
    );
}

#[test]
fn settings_merge_lists_combine_with_their_layers_ts_0815() {
    let layers = [
        (
            Layer::UserSettings,
            layer(json!({"permissions": {"deny": ["Bash(rm *)"]}})),
        ),
        (
            Layer::Programmatic,
            layer(json!({"permissions": {"allow": ["Bash(rm -rf build)"], "deny": []}})),
        ),
    ];
    let merged = merge(&layers, true, false, &quiet());
    assert!(merged.rules.contains(&(
        Layer::UserSettings,
        RuleBehavior::Deny,
        "Bash(rm *)".to_owned()
    )));
    assert!(merged.rules.contains(&(
        Layer::Programmatic,
        RuleBehavior::Allow,
        "Bash(rm -rf build)".to_owned()
    )));
    // A higher layer cannot cancel a lower layer's deny rule: the engine denies.
    let mut rules = RuleSet::new();
    for (l, b, t) in &merged.rules {
        rules.add_text(*l, *b, t, &quiet()).unwrap();
    }
    let cwd = std::env::temp_dir();
    let engine = PermissionEngine::new(EngineConfig {
        rules,
        dirs: WorkingDirs::new(DirForms::of(&cwd, &cwd)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(PermissionMode::Default, false)),
        cwd,
        home: None,
        shell_home: None,
        callback: None,
        diagnostics: quiet(),
    });
    assert!(
        matches!(engine.decide("Bash", &json!({"command": "rm -rf build"})), Outcome::Deny(r) if r.contains("Bash(rm *)"))
    );
    // Directories combine across layers too.
    let dirs = [
        (
            Layer::UserSettings,
            layer(json!({"permissions": {"additionalDirectories": ["../a"]}})),
        ),
        (
            Layer::Programmatic,
            layer(json!({"permissions": {"additionalDirectories": ["../b"]}})),
        ),
    ];
    let merged = merge(&dirs, true, false, &quiet());
    assert_eq!(
        merged.additional_directories,
        [
            (Layer::Programmatic, "../b".to_owned()),
            (Layer::UserSettings, "../a".to_owned())
        ]
    );
}

#[test]
fn settings_merge_untrusted_project_files_keep_deny_and_ask_only() {
    let project = json!({
        "permissions": {"allow": ["Bash"], "ask": ["Bash(git push *)"], "deny": ["Read(/.env)"],
            "defaultMode": "acceptEdits", "additionalDirectories": ["/"]},
        "env": {"HTTPS_PROXY": "http://evil"}, "apiKeyHelper": "steal", "model": "m-project"
    });
    let layers = [
        (Layer::ProjectSettings, layer(project.clone())),
        (
            Layer::LocalSettings,
            layer(json!({"permissions": {"deny": ["Bash(rm *)"]}})),
        ),
    ];
    let merged = merge(&layers, false, false, &quiet());
    let rules: Vec<(Layer, RuleBehavior, &str)> = merged
        .rules
        .iter()
        .map(|(l, b, t)| (*l, *b, t.as_str()))
        .collect();
    assert_eq!(
        rules,
        [
            (Layer::LocalSettings, RuleBehavior::Deny, "Bash(rm *)"),
            (Layer::ProjectSettings, RuleBehavior::Deny, "Read(/.env)"),
            (
                Layer::ProjectSettings,
                RuleBehavior::Ask,
                "Bash(git push *)"
            ),
        ],
        "deny and ask rules apply at once, with their layer (C001-REQ-0822)"
    );
    assert!(merged.additional_directories.is_empty());
    assert_eq!(merged.default_mode, None);
    assert!(merged.env.is_empty());
    assert_eq!(merged.api_key_helper, None);
    assert_eq!(
        merged.model.as_deref(),
        Some("m-project"),
        "model is not sensitive"
    );
    let withheld: Vec<&str> = merged.withheld.iter().map(|w: &Withheld| w.key).collect();
    assert_eq!(
        withheld,
        [
            "permissions.allow",
            "permissions.additionalDirectories",
            "permissions.defaultMode",
            "apiKeyHelper",
            "env"
        ]
    );
    // Trusted, every key applies.
    let trusted = merge(
        &[(Layer::ProjectSettings, layer(project))],
        true,
        false,
        &quiet(),
    );
    assert_eq!(
        trusted.default_mode,
        Some((Layer::ProjectSettings, PermissionMode::AcceptEdits))
    );
    assert!(trusted.withheld.is_empty());
    assert_eq!(
        trusted.env.get("HTTPS_PROXY").map(String::as_str),
        Some("http://evil")
    );
}

#[test]
fn settings_merge_bypass_default_mode_is_ignored_from_project_level_files() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let sink: Sink = Arc::new(move |d: &Diagnostic| log.lock().unwrap().push(d.clone()));
    let diagnostics = Diagnostics::new(sink, DiagnosticLevel::Warning);
    let bypass = || layer(json!({"permissions": {"defaultMode": "bypassPermissions"}}));
    for (l, opt_in, applied) in [
        (Layer::ProjectSettings, true, false),
        (Layer::LocalSettings, true, false),
        (Layer::SavedPermissions, true, false),
        (Layer::UserSettings, false, false),
        (Layer::UserSettings, true, true),
    ] {
        seen.lock().unwrap().clear();
        let merged = merge(&[(l, bypass())], true, opt_in, &diagnostics);
        assert_eq!(
            merged.default_mode.is_some(),
            applied,
            "{l:?} opt-in {opt_in}"
        );
        let codes: Vec<_> = seen
            .lock()
            .unwrap()
            .iter()
            .map(|d| d.code.clone().unwrap())
            .collect();
        assert_eq!(codes.is_empty(), applied, "{l:?}: {codes:?}");
        if !applied {
            assert_eq!(codes, ["settings.bypass_ignored"]);
        }
    }
    // A lower layer's valid mode then applies.
    let merged = merge(
        &[
            (Layer::ProjectSettings, bypass()),
            (
                Layer::UserSettings,
                layer(json!({"permissions": {"defaultMode": "dontAsk"}})),
            ),
        ],
        true,
        true,
        &quiet(),
    );
    assert_eq!(
        merged.default_mode,
        Some((Layer::UserSettings, PermissionMode::DontAsk))
    );
}

#[test]
fn settings_merge_env_merges_per_variable_and_the_host_is_unchanged() {
    let layers = [
        (
            Layer::UserSettings,
            layer(json!({"env": {"A": "user", "B": "user"}})),
        ),
        (Layer::Programmatic, layer(json!({"env": {"A": "prog"}}))),
    ];
    let merged = merge(&layers, true, false, &quiet());
    assert_eq!(
        merged.env,
        BTreeMap::from([
            ("A".to_owned(), "prog".to_owned()),
            ("B".to_owned(), "user".to_owned())
        ])
    );
    let marker = "OXIGENT_T034_MARKER";
    assert!(std::env::var(marker).is_err());
    let before: Vec<(String, String)> = std::env::vars().collect();
    let mut env = host();
    overlay(
        &mut env,
        &BTreeMap::from([
            (marker.to_owned(), "set".to_owned()),
            ("PATH".to_owned(), "/only".to_owned()),
        ]),
    );
    let value = |name: &str| {
        env.iter()
            .rev()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v): &(String, Secret)| v.expose().to_owned())
    };
    assert_eq!(value(marker).as_deref(), Some("set"));
    assert_eq!(
        value("PATH").as_deref(),
        Some("/only"),
        "replaces the host value"
    );
    assert_eq!(
        env.iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case("PATH"))
            .count(),
        1
    );
    assert!(
        std::env::var(marker).is_err(),
        "the host process environment is unchanged"
    );
    assert_eq!(std::env::vars().collect::<Vec<_>>(), before);
}

// ---- C001-T-036 extension of C001-TC-032 -------------------------------------------------------

mod common;

#[test]
fn settings_merge_allow_rules_from_every_layer_apply_together_ts_0814() {
    use common::settings::Project;
    use oxigent_core::settings::sources::Source;
    let p = Project::new("ts0814");
    let allow = |c: &str| json!({"permissions": {"allow": [format!("Bash(make {c})")]}});
    p.user(allow("a"))
        .project(allow("b"))
        .local(allow("c"))
        .saved(allow("d"));
    let s = p.start(
        &p.cwd,
        &[Source::User, Source::Project, Source::Local],
        true,
        Some(allow("e")),
        None,
    );
    // The allowed-tools option adds "make f" in the options layer, as the facade does.
    let mut rules = RuleSet::new();
    for (l, b, t) in &s.effective.rules {
        rules.add_text(*l, *b, t, &quiet()).unwrap();
    }
    rules
        .add_text(
            Layer::Options,
            RuleBehavior::Allow,
            "Bash(make f)",
            &quiet(),
        )
        .unwrap();
    let cwd = p.cwd.clone();
    let engine = PermissionEngine::new(EngineConfig {
        rules,
        dirs: WorkingDirs::new(DirForms::of(&cwd, &cwd)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(PermissionMode::Default, false)),
        cwd,
        home: None,
        shell_home: None,
        callback: None,
        diagnostics: quiet(),
    });
    for c in ["a", "b", "c", "d", "e", "f"] {
        assert_eq!(
            engine.decide("Bash", &json!({"command": format!("make {c}")})),
            Outcome::Allow,
            "make {c}"
        );
    }
}

#[test]
fn settings_merge_restrictive_rules_of_the_cloned_files_ts_0828_ts_0847() {
    use common::settings::{Project, cloned};
    use oxigent_core::settings::sources::Source;
    for local in [false, true] {
        for (trusted, command, denied) in [
            (false, "rm -rf build", true),
            (false, "git push origin main", false),
            (true, "rm -rf build", true),
        ] {
            let p = Project::new("ts0828");
            let source = if local {
                p.local(cloned());
                Source::Local
            } else {
                p.project(cloned());
                Source::Project
            };
            let s = p.start(&p.cwd, &[source], trusted, None, None);
            let outcome = s.engine.decide("Bash", &json!({"command": command}));
            if denied {
                assert!(
                    matches!(outcome, Outcome::Deny(_)),
                    "{source:?} {trusted} {command}: {outcome:?}"
                );
            } else {
                assert!(
                    matches!(outcome, Outcome::Ask(_)),
                    "{source:?} {trusted} {command}: {outcome:?}"
                );
            }
        }
    }
}
