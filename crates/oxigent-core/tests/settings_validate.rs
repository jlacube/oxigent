//! C001-TC-031, module level (C001-T-033): every invalid-entry kind of C001-TS-0821 dropped from
//! the typed layer with one `settings.invalid_entry` warning naming the file and the key while the
//! other entries stay; every text of C001-TS-0822 an empty layer with one warning naming the file;
//! the programmatic layer of C001-TS-0825 parsed into a typed layer; the minimum of C001-TS-0854
//! kept; fixture files checked against `settings.schema.json` through the C001-T-008 harness.
//! C001-TS-0827 runs in `crates/oxigent/tests/settings_validate.rs` (it builds options).
//! C001-T-035 and C001-T-036 add the other scenarios of C001-TC-031 to this file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/src/schema.rs"]
mod schema;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use oxigent_core::diagnostics::{Diagnostics, Sink};
use oxigent_core::permission::rules::Layer;
use oxigent_core::settings::load::{Content, Loaded};
use oxigent_core::settings::validate::{LayerSettings, file_layer, validate};
use oxigent_protocol::{Diagnostic, DiagnosticLevel, PermissionMode};
use proptest::prelude::*;
use serde_json::{Value, json};

fn capture() -> (Diagnostics, Arc<Mutex<Vec<Diagnostic>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let sink: Sink = Arc::new(move |d: &Diagnostic| log.lock().unwrap().push(d.clone()));
    (Diagnostics::new(sink, DiagnosticLevel::Debug), seen)
}

fn user_file() -> PathBuf {
    PathBuf::from("/store/settings.json")
}

fn loaded(content: Content) -> Loaded {
    Loaded {
        layer: Layer::UserSettings,
        path: user_file(),
        content,
    }
}

fn warnings(seen: &Arc<Mutex<Vec<Diagnostic>>>) -> Vec<Diagnostic> {
    seen.lock()
        .unwrap()
        .iter()
        .filter(|d| d.level == DiagnosticLevel::Warning)
        .cloned()
        .collect()
}

#[test]
fn settings_validate_invalid_entries_are_dropped_with_one_warning_ts_0821() {
    let rows = [
        (
            json!({"model": 42, "permissions": {"deny": ["Bash(rm *)"]}}),
            "model",
        ),
        (
            json!({"permissions": {"deny": ["Bash(rm *)", "Bash(make"]}}),
            "permissions.deny",
        ),
        (
            json!({"permissions": {"allow": "Bash(make)", "deny": ["Bash(rm *)"]}}),
            "permissions.allow",
        ),
        (
            json!({"permissions": {"defaultMode": "yolo", "deny": ["Bash(rm *)"]}}),
            "permissions.defaultMode",
        ),
        (
            json!({"autoCompactWindow": 99999, "permissions": {"deny": ["Bash(rm *)"]}}),
            "autoCompactWindow",
        ),
    ];
    for (content, key) in rows {
        let (diagnostics, seen) = capture();
        let layer = file_layer(&loaded(Content::Json(content.clone())), &diagnostics);
        assert_eq!(layer.deny, ["Bash(rm *)"], "{key}: the other entries stay");
        let w = warnings(&seen);
        assert_eq!(w.len(), 1, "{key}: one warning: {w:?}");
        assert_eq!(w[0].code.as_deref(), Some("settings.invalid_entry"));
        assert!(
            w[0].message.contains(&user_file().display().to_string()),
            "{}",
            w[0].message
        );
        assert!(w[0].message.contains(key), "{}", w[0].message);
        // Values are never named.
        for value in ["42", "Bash(make", "yolo", "99999"] {
            if !key.contains("deny") || value != "Bash(make" {
                assert!(!w[0].message.contains(value), "{key}: {}", w[0].message);
            }
        }
        assert!(!w[0].message.contains("Bash(make"), "{}", w[0].message);
    }
}

#[test]
fn settings_validate_every_kind_of_entry() {
    let (layer, errors) = validate(&json!({
        "permissions": {
            "allow": ["Read", 7, "Web*"],
            "ask": ["Bash(git push *)"],
            "deny": "Bash(rm *)",
            "defaultMode": "acceptEdits",
            "additionalDirectories": ["../lib", ""],
            "blockReadsOutsideWorkingDirectories": true,
            "blockWritesOutsideWorkingDirectories": "yes"
        },
        "env": {"A": "1", "B": 2},
        "apiKeyHelper": "",
        "model": "opus",
        "autoCompactWindow": -5,
        "unknownKey": {"anything": true}
    }));
    assert_eq!(
        layer.allow,
        ["Read", "Web*"],
        "an ignored allow-star rule is kept for its warning"
    );
    assert_eq!(layer.ask, ["Bash(git push *)"]);
    assert!(layer.deny.is_empty());
    assert_eq!(layer.default_mode, Some(PermissionMode::AcceptEdits));
    assert_eq!(layer.additional_directories, ["../lib"]);
    assert_eq!(layer.block_reads, Some(true));
    assert_eq!(layer.block_writes, None);
    assert_eq!(layer.env.get("A").map(String::as_str), Some("1"));
    assert!(!layer.env.contains_key("B"));
    assert_eq!(layer.api_key_helper, None);
    assert_eq!(layer.model.as_deref(), Some("opus"));
    assert_eq!(layer.auto_compact_window, None);
    let keys: Vec<&str> = errors.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "permissions.allow",
            "permissions.deny",
            "permissions.additionalDirectories",
            "permissions.blockWritesOutsideWorkingDirectories",
            "env.B",
            "apiKeyHelper",
            "autoCompactWindow",
        ],
        "unknown keys give no error"
    );
    let (_, errors) = validate(&json!(["not", "an", "object"]));
    assert_eq!(errors[0].key, "(root)");
    let (_, errors) = validate(&json!({"permissions": []}));
    assert_eq!(errors[0].key, "permissions");
}

#[test]
fn settings_validate_unparseable_files_are_empty_with_one_warning_ts_0822() {
    for text in [
        r#"{"permissions":"#,
        r#"{"permissions":{"allow":["Bash(*)"],}}"#,
        r#"// comment followed by {"permissions":{}}"#,
    ] {
        let parsed = serde_json::from_str::<Value>(text);
        assert!(parsed.is_err(), "{text}: strict JSON");
        let (diagnostics, seen) = capture();
        let local = Loaded {
            layer: Layer::LocalSettings,
            path: PathBuf::from("/work/proj/.claude/settings.local.json"),
            content: Content::Invalid(parsed.unwrap_err().to_string()),
        };
        assert_eq!(file_layer(&local, &diagnostics), LayerSettings::default());
        let w = warnings(&seen);
        assert_eq!(w.len(), 1, "{text}");
        assert_eq!(w[0].code.as_deref(), Some("settings.invalid_file"));
        assert!(
            w[0].message.contains("settings.local.json"),
            "{}",
            w[0].message
        );
    }
    let (diagnostics, seen) = capture();
    assert_eq!(
        file_layer(&loaded(Content::Missing), &diagnostics),
        LayerSettings::default()
    );
    assert!(warnings(&seen).is_empty(), "a missing file warns nothing");
}

#[test]
fn settings_validate_the_programmatic_layer_parses_ts_0825_and_the_minimum_stays_ts_0854() {
    let (layer, errors) = validate(&json!({"permissions": {"deny": ["Bash(make *)"]}}));
    assert!(errors.is_empty());
    assert_eq!(layer.deny, ["Bash(make *)"]);
    let (diagnostics, seen) = capture();
    let layer = file_layer(
        &loaded(Content::Json(json!({"autoCompactWindow": 100_000}))),
        &diagnostics,
    );
    assert_eq!(layer.auto_compact_window, Some(100_000));
    assert!(
        warnings(&seen)
            .iter()
            .all(|d| d.code.as_deref() != Some("settings.invalid_entry"))
    );
}

#[test]
fn settings_validate_fixtures_agree_with_the_published_schema() {
    let schemas = schema::Schemas::published().unwrap();
    let reference = "settings.schema.json";
    let valid = json!({
        "permissions": {"allow": ["Bash(make *)"], "ask": ["Edit(/src/**)"], "deny": ["*"],
            "defaultMode": "dontAsk", "additionalDirectories": ["../lib"],
            "blockReadsOutsideWorkingDirectories": false, "blockWritesOutsideWorkingDirectories": true},
        "env": {"HTTPS_PROXY": "http://proxy:8080"}, "apiKeyHelper": "pass show key",
        "model": "opus", "autoCompactWindow": 100000, "otherKey": 1
    });
    if let Err(v) = schemas.validate(reference, &valid) {
        panic!("{v:?}");
    }
    assert!(
        validate(&valid).1.is_empty(),
        "the schema and the validator agree on a valid file"
    );
    for invalid in [
        json!({"model": 42}),
        json!({"permissions": {"allow": "Bash(ls)"}}),
        json!({"permissions": {"defaultMode": "yolo"}}),
        json!({"autoCompactWindow": 99999}),
        json!({"permissions": {"deny": ["Bash(make"]}}),
        json!({"env": {"A": 1}}),
    ] {
        assert!(schemas.validate(reference, &invalid).is_err(), "{invalid}");
        assert!(
            !validate(&invalid).1.is_empty(),
            "{invalid}: the validator agrees"
        );
    }
}

proptest! {
    /// No JSON value panics the validator (C001-NFR-009).
    #[test]
    fn settings_validate_never_panics(text in "\\PC{0,200}") {
        if let Ok(value) = serde_json::from_str::<Value>(&text) {
            let _ = validate(&value);
        }
        let _ = validate(&json!({"permissions": {"allow": [text.clone()], "deny": [text.clone()]}, "env": {text.clone(): text}}));
    }
}

// ---- C001-T-035 extension of C001-TC-031: permission outcomes through the built-in names ------

mod common;

use common::settings::Project;
use oxigent_core::permission::engine::Outcome;
use oxigent_core::settings::sources::Source;

fn rm() -> Value {
    json!({"command": "rm -rf build"})
}

#[test]
fn settings_validate_an_invalid_entry_leaves_the_deny_rule_ts_0821() {
    let rows = [
        (
            json!({"model": 42, "permissions": {"deny": ["Bash(rm *)"]}}),
            "model",
        ),
        (
            json!({"permissions": {"deny": ["Bash(rm *)", "Bash(make"]}}),
            "permissions.deny",
        ),
        (
            json!({"permissions": {"allow": "Bash(make)", "deny": ["Bash(rm *)"]}}),
            "permissions.allow",
        ),
        (
            json!({"permissions": {"defaultMode": "yolo", "deny": ["Bash(rm *)"]}}),
            "permissions.defaultMode",
        ),
        (
            json!({"autoCompactWindow": 99999, "permissions": {"deny": ["Bash(rm *)"]}}),
            "autoCompactWindow",
        ),
    ];
    for (content, key) in rows {
        let p = Project::new("ts0821");
        p.user(content);
        let s = p.start(&p.cwd, &[Source::User], false, None, None);
        assert!(
            matches!(s.engine.decide("Bash", &rm()), Outcome::Deny(_)),
            "{key}: denied"
        );
        assert_eq!(s.warnings.len(), 1, "{key}");
        assert_eq!(
            s.warnings[0].code.as_deref(),
            Some("settings.invalid_entry")
        );
        assert!(
            s.warnings[0].message.contains(key),
            "{}",
            s.warnings[0].message
        );
        assert!(
            s.warnings[0].message.contains("settings.json"),
            "{}",
            s.warnings[0].message
        );
    }
}

#[test]
fn settings_validate_an_unparseable_file_is_skipped_ts_0822() {
    for text in [
        r#"{"permissions":"#,
        r#"{"permissions":{"allow":["Bash(*)"],}}"#,
        r#"// comment followed by {"permissions":{}}"#,
    ] {
        let p = Project::new("ts0822");
        p.user(json!({"permissions": {"deny": ["Bash(rm *)"]}}))
            .local_text(text);
        let s = p.start(&p.cwd, &[Source::User, Source::Local], false, None, None);
        assert!(
            matches!(s.engine.decide("Bash", &rm()), Outcome::Deny(_)),
            "{text}"
        );
        assert_eq!(s.warnings.len(), 1, "{text}");
        assert!(
            s.warnings[0].message.contains("settings.local.json"),
            "{}",
            s.warnings[0].message
        );
    }
}

#[test]
fn settings_validate_the_programmatic_layer_applies_with_and_without_sources_ts_0825() {
    let make = json!({"command": "make release"});
    for sources in [vec![], vec![Source::User, Source::Project, Source::Local]] {
        let p = Project::new("ts0825");
        let s = p.start(
            &p.cwd,
            &sources,
            false,
            Some(json!({"permissions": {"deny": ["Bash(make *)"]}})),
            None,
        );
        assert!(
            matches!(s.engine.decide("Bash", &make), Outcome::Deny(_)),
            "{sources:?}"
        );
    }
}

#[test]
fn settings_validate_programmatic_settings_need_no_trust_ts_0826() {
    let p = Project::new("ts0826");
    p.project(common::settings::cloned());
    let s = p.start(
        &p.cwd,
        &[Source::Project],
        false,
        Some(json!({"permissions": {"allow": ["Bash(make release)"]}})),
        None,
    );
    assert_eq!(
        s.engine.decide("Bash", &json!({"command": "make release"})),
        Outcome::Allow
    );
}
