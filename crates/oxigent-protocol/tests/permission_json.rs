//! C001-TC-105: the JSON form of the permission values (C001-IF-002 §6, C001-IF-003 `$defs`;
//! Q-permjson-01, defect D-001).
//!
//! C001-TS-07501: one update per kind and destination round-trips through its snake_case JSON,
//! compared as parsed JSON values. C001-TS-07502: the reference camelCase spellings, `cliArg`, an
//! empty specifier and an unknown behaviour fail deserialisation. The schema-validity assertions
//! of both scenarios (C001-T-008) go through the schema registry helper of `oxigent-it`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/src/schema.rs"]
mod schema;

use std::path::PathBuf;
use std::sync::LazyLock;

use oxigent_protocol::{
    PermissionMode, PermissionRule, PermissionUpdate, PermissionUpdateKind, RuleBehavior,
    UpdateDestination,
};
use schema::Schemas;
use serde_json::{Value, json};

static SCHEMAS: LazyLock<Schemas> =
    LazyLock::new(|| Schemas::published().expect("schemas/v1 loads"));

/// A `$defs` entry of `message.schema.json`.
fn def(name: &str) -> String {
    format!("message.schema.json#/$defs/{name}")
}

fn rule(tool: &str, specifier: Option<&str>) -> PermissionRule {
    PermissionRule::new(tool, specifier.map(str::to_owned)).expect("valid rule")
}

/// The example rows of C001-TS-07501: value and expected JSON text.
fn ts_07501_rows() -> Vec<(&'static str, PermissionUpdate, &'static str)> {
    vec![
        (
            "add-rules / local",
            PermissionUpdate::new(
                PermissionUpdateKind::AddRules {
                    behavior: RuleBehavior::Allow,
                    rules: vec![rule("Read", Some("//home/u/lib"))],
                },
                UpdateDestination::Local,
            ),
            r#"{"type":"add_rules","behavior":"allow","rules":[{"tool_name":"Read","specifier":"//home/u/lib"}],"destination":"local_settings"}"#,
        ),
        (
            "replace-rules / project",
            PermissionUpdate::new(
                PermissionUpdateKind::ReplaceRules {
                    behavior: RuleBehavior::Deny,
                    rules: vec![rule("WebSearch", None)],
                },
                UpdateDestination::Project,
            ),
            r#"{"type":"replace_rules","behavior":"deny","rules":[{"tool_name":"WebSearch"}],"destination":"project_settings"}"#,
        ),
        (
            "remove-rules / user",
            PermissionUpdate::new(
                PermissionUpdateKind::RemoveRules {
                    behavior: RuleBehavior::Ask,
                    rules: vec![rule("Bash", Some("npm run test:*"))],
                },
                UpdateDestination::User,
            ),
            r#"{"type":"remove_rules","behavior":"ask","rules":[{"tool_name":"Bash","specifier":"npm run test:*"}],"destination":"user_settings"}"#,
        ),
        (
            "set-mode / session",
            PermissionUpdate::new(
                PermissionUpdateKind::SetMode {
                    mode: PermissionMode::AcceptEdits,
                },
                UpdateDestination::Session,
            ),
            r#"{"type":"set_mode","mode":"acceptEdits","destination":"session"}"#,
        ),
        (
            "add-dirs / user",
            PermissionUpdate::new(
                PermissionUpdateKind::AddDirectories {
                    directories: vec![PathBuf::from("/home/u/lib")],
                },
                UpdateDestination::User,
            ),
            r#"{"type":"add_directories","directories":["/home/u/lib"],"destination":"user_settings"}"#,
        ),
        (
            "remove-dirs / session",
            PermissionUpdate::new(
                PermissionUpdateKind::RemoveDirectories {
                    directories: vec![PathBuf::from("/home/u/lib")],
                },
                UpdateDestination::Session,
            ),
            r#"{"type":"remove_directories","directories":["/home/u/lib"],"destination":"session"}"#,
        ),
    ]
}

/// The example rows of C001-TS-07502.
const TS_07502_ROWS: [(&str, &str); 6] = [
    (
        "camelCase type",
        r#"{"type":"addRules","behavior":"allow","rules":[{"tool_name":"Read"}],"destination":"session"}"#,
    ),
    (
        "camelCase destination",
        r#"{"type":"add_rules","behavior":"allow","rules":[{"tool_name":"Read"}],"destination":"localSettings"}"#,
    ),
    (
        "camelCase rule field",
        r#"{"type":"add_rules","behavior":"allow","rules":[{"toolName":"Read"}],"destination":"session"}"#,
    ),
    (
        "destination cliArg",
        r#"{"type":"add_rules","behavior":"allow","rules":[{"tool_name":"Read"}],"destination":"cliArg"}"#,
    ),
    (
        "empty specifier",
        r#"{"type":"add_rules","behavior":"allow","rules":[{"tool_name":"Read","specifier":""}],"destination":"session"}"#,
    ),
    (
        "unknown behaviour",
        r#"{"type":"add_rules","behavior":"maybe","rules":[{"tool_name":"Read"}],"destination":"session"}"#,
    ),
];

#[test]
fn ts_07501_each_kind_and_destination_round_trips_through_snake_case_json() {
    for (row, update, expected) in ts_07501_rows() {
        let text = serde_json::to_string(&update).expect("serialises");
        let written: Value = serde_json::from_str(&text).expect("valid JSON");
        let expected: Value = serde_json::from_str(expected).expect("expected JSON");
        assert_eq!(written, expected, "{row}");
        SCHEMAS.assert_valid(&def("PermissionUpdate"), &written);
        for rule in written
            .get("rules")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            SCHEMAS.assert_valid(&def("PermissionRule"), rule);
            SCHEMAS.assert_valid(&def("RuleBehavior"), &written["behavior"]);
        }
        SCHEMAS.assert_valid(&def("UpdateDestination"), &written["destination"]);
        let read: PermissionUpdate = serde_json::from_str(&text).expect("deserialises");
        assert_eq!(read, update, "{row}");
    }
}

#[test]
fn ts_07502_reference_spellings_and_invalid_values_fail_deserialisation() {
    for (case, text) in TS_07502_ROWS {
        let result = serde_json::from_str::<PermissionUpdate>(text);
        assert!(result.is_err(), "{case}: {result:?}");
        let value: Value = serde_json::from_str(text).expect("valid JSON");
        SCHEMAS.assert_invalid(&def("PermissionUpdate"), &value);
    }
}

#[test]
fn every_destination_and_behaviour_has_its_snake_case_spelling() {
    let destinations = [
        (UpdateDestination::Session, "session"),
        (UpdateDestination::Project, "project_settings"),
        (UpdateDestination::Local, "local_settings"),
        (UpdateDestination::User, "user_settings"),
    ];
    for (destination, text) in destinations {
        assert_eq!(
            serde_json::to_value(destination).expect("serialises"),
            json!(text)
        );
        SCHEMAS.assert_valid(&def("UpdateDestination"), &json!(text));
        assert_eq!(
            serde_json::from_value::<UpdateDestination>(json!(text)).expect("reads"),
            destination
        );
    }
    for old in [
        "project",
        "local",
        "user",
        "projectSettings",
        "userSettings",
        "cliArg",
    ] {
        assert!(
            serde_json::from_value::<UpdateDestination>(json!(old)).is_err(),
            "{old}"
        );
        SCHEMAS.assert_invalid(&def("UpdateDestination"), &json!(old));
    }
    for (behavior, text) in [
        (RuleBehavior::Allow, "allow"),
        (RuleBehavior::Ask, "ask"),
        (RuleBehavior::Deny, "deny"),
    ] {
        assert_eq!(
            serde_json::to_value(behavior).expect("serialises"),
            json!(text)
        );
        SCHEMAS.assert_valid(&def("RuleBehavior"), &json!(text));
    }
    SCHEMAS.assert_invalid(&def("RuleBehavior"), &json!("block"));
}

#[cfg(unix)]
#[test]
fn a_directory_that_is_not_valid_unicode_fails_serialisation() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let update = PermissionUpdate::new(
        PermissionUpdateKind::AddDirectories {
            directories: vec![PathBuf::from(OsStr::from_bytes(b"/srv/\xff"))],
        },
        UpdateDestination::Session,
    );
    assert!(serde_json::to_string(&update).is_err());
}

#[cfg(windows)]
#[test]
fn a_directory_that_is_not_valid_unicode_fails_serialisation() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    // A lone surrogate is not valid Unicode.
    let path = OsString::from_wide(&[u16::from(b'C'), u16::from(b':'), 0xD800]);
    let update = PermissionUpdate::new(
        PermissionUpdateKind::RemoveDirectories {
            directories: vec![PathBuf::from(path)],
        },
        UpdateDestination::Session,
    );
    assert!(serde_json::to_string(&update).is_err());
}
