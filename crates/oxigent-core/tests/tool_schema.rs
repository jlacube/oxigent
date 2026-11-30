//! Module-level part of C001-TC-018 (C001-T-020): the tool-name rule, dialect selection, and the
//! schema compile and validate functions, including external and in-document references with
//! the recording connector installed, refused regex constructs and the linear-time pattern check.
//! The scenarios as written run in C001-TC-107 (C001-T-116) and the C001-T-113 extension.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::sync::Arc;
use std::time::{Duration, Instant};

use oxigent_core::tools::registry::{BUILTIN_NAMES, Registry, RegistryError, is_valid_tool_name};
use oxigent_core::tools::schema::{compile, dialect, invalid_input_text};
use oxigent_model::net::test_connector::{self, RecordingConnector};
use serde_json::json;

#[test]
fn tool_names_follow_the_messages_api_pattern() {
    for good in [
        "a",
        "echo",
        "lookup_order",
        "x-1",
        &"a".repeat(64),
        "ABC_def-0",
    ] {
        assert!(is_valid_tool_name(good), "{good}");
    }
    for bad in ["", " echo", "echo!", "naïve", "a.b", "a/b", &"a".repeat(65)] {
        assert!(!is_valid_tool_name(bad), "{bad}");
    }
}

#[test]
fn tool_registry_rejects_bad_duplicate_reserved_names_and_schemas() {
    let mut registry = Registry::new();
    let schema = json!({"type": "object"});
    registry
        .add("echo", "Echo", schema.clone(), false)
        .expect("valid");
    assert_eq!(
        registry.add("echo", "again", schema.clone(), false).err(),
        Some(RegistryError::DuplicateToolName("echo".to_owned()))
    );
    for builtin in BUILTIN_NAMES {
        assert_eq!(
            registry.add(builtin, "x", schema.clone(), false).err(),
            Some(RegistryError::ReservedToolName(builtin.to_owned()))
        );
    }
    assert_eq!(
        registry.add("bad name", "x", schema.clone(), false).err(),
        Some(RegistryError::InvalidToolName("bad name".to_owned()))
    );
    let error = registry
        .add("arr", "x", json!({"type": "array"}), false)
        .expect_err("schema");
    assert!(matches!(error, RegistryError::InvalidInputSchema { ref tool, .. } if tool == "arr"));
    registry
        .add("second", "Second", schema, true)
        .expect("valid");
    let names: Vec<String> = registry
        .definitions()
        .iter()
        .map(|d| d["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["echo", "second"], "registration order");
    assert_eq!(
        registry.definitions()[0],
        json!({"name": "echo", "description": "Echo", "input_schema": {"type": "object"}})
    );
    assert!(registry.get("second").expect("present").read_only);
}

#[test]
fn tool_schema_dialects() {
    for (schema, ok) in [
        (json!({"type": "object"}), true),
        (
            json!({"$schema": "https://json-schema.org/draft/2020-12/schema", "type": "object"}),
            true,
        ),
        (
            json!({"$schema": "http://json-schema.org/draft-07/schema#", "type": "object"}),
            true,
        ),
        (
            json!({"$schema": "https://json-schema.org/draft/2019-09/schema", "type": "object"}),
            false,
        ),
        (
            json!({"$schema": "http://json-schema.org/draft-04/schema#", "type": "object"}),
            false,
        ),
        (json!({"$schema": 7, "type": "object"}), false),
    ] {
        assert_eq!(dialect(&schema).is_ok(), ok, "{schema}");
        assert_eq!(compile(&schema).is_ok(), ok, "{schema}");
    }
    // draft-07 semantics: `items` as an array is tuple validation there.
    let tuple = compile(&json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "type": "object",
        "properties": {"pair": {"type": "array", "items": [{"type": "string"}, {"type": "integer"}]}}
    }))
    .expect("draft-07 tuple");
    assert!(tuple.validate(&json!({"pair": ["a", 1]})).is_ok());
    assert!(tuple.validate(&json!({"pair": [1, "a"]})).is_err());
}

#[test]
fn tool_schema_top_level_shape() {
    for bad in [
        json!([]),
        json!("object"),
        json!({}),
        json!({"type": "string"}),
        json!({"type": ["object"]}),
    ] {
        assert!(compile(&bad).is_err(), "{bad}");
    }
    let unknown_keyword = json!({"type": "object", "x-ui": {"widget": "text"}});
    assert!(
        compile(&unknown_keyword).is_ok(),
        "unknown keywords are ignored"
    );
    let broken = json!({"type": "object", "properties": {"n": {"type": 5}}});
    assert!(
        compile(&broken).is_err(),
        "does not compile under its dialect"
    );
}

#[test]
fn tool_schema_external_references_fail_without_any_access() {
    let recording = Arc::new(RecordingConnector::new());
    test_connector::install(recording.clone());
    for target in [
        "https://example.com/schemas/order.json",
        "http://127.0.0.1:9/x.json",
        "file:///etc/passwd",
        "other-document.json",
        "../shared/defs.json#/$defs/id",
    ] {
        let schema = json!({"type": "object", "properties": {"x": {"$ref": target}}});
        let error = compile(&schema).expect_err(target);
        assert!(
            error.reason.contains("external reference") || error.reason.contains(target),
            "{target}: {}",
            error.reason
        );
    }
    assert!(
        recording.records().is_empty(),
        "no lookup and no connection"
    );
    test_connector::uninstall();
}

#[test]
fn tool_schema_in_document_references_resolve() {
    let schema = compile(&json!({
        "type": "object",
        "properties": {
            "a": {"$ref": "#/$defs/positive"},
            "b": {"$ref": "#/definitions/name"},
            "c": {"$ref": "#flag"},
            "d": {"$ref": "https://tools.invalid/embedded"}
        },
        "$defs": {
            "positive": {"type": "integer", "minimum": 1},
            "flag": {"$anchor": "flag", "type": "boolean"},
            "embedded": {"$id": "https://tools.invalid/embedded", "type": "string"}
        },
        "definitions": {"name": {"type": "string", "minLength": 1}}
    }))
    .expect("in-document references resolve");
    assert!(
        schema
            .validate(&json!({"a": 2, "b": "x", "c": true, "d": "s"}))
            .is_ok()
    );
    let violations = schema
        .validate(&json!({"a": 0, "b": "", "c": "no", "d": 1}))
        .expect_err("invalid");
    let paths: Vec<&str> = violations
        .iter()
        .map(|v| v.instance_path.as_str())
        .collect();
    for path in ["/a", "/b", "/c", "/d"] {
        assert!(paths.contains(&path), "{paths:?}");
    }
}

#[test]
fn tool_schema_look_around_and_backreferences_are_refused() {
    for pattern in [
        "(?=a)b",
        "(?!a)b",
        "(?<=a)b",
        "(?<!a)b",
        "(a)\\1",
        "(?<n>a)\\k<n>",
    ] {
        for schema in [
            json!({"type": "object", "properties": {"s": {"type": "string", "pattern": pattern}}}),
            json!({"type": "object", "patternProperties": {pattern: {"type": "string"}}}),
        ] {
            let error = compile(&schema).expect_err(pattern);
            // The reason names the pattern, as written or JSON-escaped (`"(a)\1"`).
            let escaped = serde_json::to_string(pattern).expect("string");
            assert!(
                error.reason.contains(pattern) || error.reason.contains(&escaped),
                "{pattern}: {}",
                error.reason
            );
        }
    }
    for pattern in ["^[a-z]+$", "\\d{3}-\\d{4}", "^(foo|bar)$"] {
        let schema =
            json!({"type": "object", "properties": {"s": {"type": "string", "pattern": pattern}}});
        assert!(compile(&schema).is_ok(), "{pattern}");
    }
}

#[test]
fn tool_schema_patterns_run_in_linear_time() {
    let schema = compile(&json!({
        "type": "object",
        "properties": {"s": {"type": "string", "pattern": "^(a+)+$"}}
    }))
    .expect("compiles");
    let hostile = format!("{}!", "a".repeat(100_000));
    let started = Instant::now();
    let result = schema.validate(&json!({"s": hostile}));
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "{:?}",
        started.elapsed()
    );
    assert!(result.is_err());
}

#[test]
fn tool_schema_invalid_input_names_paths() {
    let schema = compile(&json!({
        "type": "object",
        "required": ["path"],
        "properties": {"path": {"type": "string"}, "limit": {"type": "integer"}},
        "additionalProperties": false
    }))
    .expect("compiles");
    let violations = schema
        .validate(&json!({"limit": "ten", "extra": 1}))
        .expect_err("invalid");
    let text = invalid_input_text("Read", &violations);
    assert!(text.starts_with("Invalid input for Read: "), "{text}");
    assert!(text.contains("/limit"), "{text}");
    assert!(text.contains("path"), "{text}");
    // Formats are annotations only.
    let formats = compile(
        &json!({"type": "object", "properties": {"e": {"type": "string", "format": "email"}}}),
    )
    .expect("compiles");
    assert!(formats.validate(&json!({"e": "not an email"})).is_ok());
}
