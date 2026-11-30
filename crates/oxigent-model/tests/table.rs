//! Module-level part of C001-TC-008 (C001-T-010): the compiled model table validates against
//! C001-IF-015, every alias resolves to its model ID, a non-alias value passes unchanged, and no
//! model gives the table's default. The scenarios C001-TS-02023 to C001-TS-02025 run in the
//! C001-T-115 extension (`crates/oxigent-it/tests/model_selection.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/src/schema.rs"]
mod schema;

use oxigent_model::table::{Effort, ModelTable, PriorRead};
use serde_json::Value;

const DATA: &str = include_str!("../data/model-table.json");

fn table() -> &'static ModelTable {
    ModelTable::release().expect("the compiled table parses")
}

#[test]
fn table_validates_against_the_model_table_schema() {
    let schemas = schema::Schemas::published().expect("schemas/v1 loads");
    let value: Value = serde_json::from_str(DATA).expect("JSON");
    schemas.assert_valid("model-table.schema.json", &value);
}

#[test]
fn table_records_its_review_date() {
    // The schema allows no extra field, so the review date sits in the README next to the table
    // (defect D-002).
    let readme = include_str!("../data/README.md");
    assert!(
        readme.contains("**Reviewed:** 2026-"),
        "review date missing"
    );
}

#[test]
fn every_alias_resolves_to_a_model_of_the_table() {
    let table = table();
    for alias in ["opus", "sonnet", "haiku"] {
        let id = table.resolve(alias);
        assert_ne!(id, alias, "{alias} is an alias");
        assert!(table.model(id).is_some(), "{alias} -> {id} is not a model");
    }
    for (alias, id) in table.aliases() {
        assert_eq!(table.resolve(alias), id);
        assert!(table.model(id).is_some(), "{alias} -> {id}");
    }
}

#[test]
fn a_non_alias_value_passes_unchanged() {
    let table = table();
    for value in [
        "claude-opus-5-5",
        "my-gateway/claude-x",
        "OPUS",
        "",
        "claude-future-9",
    ] {
        assert_eq!(table.resolve(value), value);
    }
}

#[test]
fn no_model_gives_the_tables_default() {
    let table = table();
    let default = table.default_model();
    assert!(
        table.model(default).is_some(),
        "default {default} is a model"
    );
    assert_eq!(table.model_or_default(None), default);
    assert_eq!(
        table.model_or_default(Some("haiku")),
        table.resolve("haiku")
    );
    assert_eq!(table.model_or_default(Some("gw-1")), "gw-1");
}

#[test]
fn a_model_outside_the_table_gets_the_schema_fallbacks() {
    let table = table();
    let id = "claude-not-in-table";
    assert_eq!(table.context_window(id), 200_000);
    assert_eq!(table.max_output_tokens(id), 32_000);
    assert!(!table.offers_adaptive_thinking(id));
    assert!(table.supports_enabled_thinking(id));
    assert!(table.supports_effort(id, Effort::Max));
    assert_eq!(table.prior_read(id), PriorRead::Required);
    assert!(table.prices(id).is_none());
}

#[test]
fn lookups_follow_the_table_for_a_listed_model() {
    let table = table();
    let id = table.resolve("opus");
    let model = table.model(id).expect("listed");
    assert_eq!(table.context_window(id), model.context_window);
    assert_eq!(table.max_output_tokens(id), model.max_output_tokens);
    assert_eq!(table.offers_adaptive_thinking(id), model.thinking.adaptive);
    assert_eq!(table.supports_enabled_thinking(id), model.thinking.enabled);
    for effort in [
        Effort::Low,
        Effort::Medium,
        Effort::High,
        Effort::Xhigh,
        Effort::Max,
    ] {
        assert_eq!(
            table.supports_effort(id, effort),
            model.effort.contains(&effort)
        );
    }
    assert_eq!(table.prices(id), model.prices.as_ref());
}

#[test]
fn an_invalid_table_is_an_error_not_a_panic() {
    assert!(ModelTable::parse("{").is_err());
    assert!(
        ModelTable::parse(r#"{"version": 2, "default_model": "a", "aliases": {}, "models": {}}"#)
            .is_err()
    );
    let dangling = r#"{"version": 1, "default_model": "m",
        "aliases": {"opus": "m", "sonnet": "m", "haiku": "gone"},
        "models": {"m": {"context_window": 1, "max_output_tokens": 1,
            "thinking": {"adaptive": false, "enabled": false}, "effort": [], "prior_read": "required"}}}"#;
    let error = ModelTable::parse(dangling).expect_err("alias to a missing model");
    assert!(error.to_string().contains("gone"), "{error}");
    let no_default = dangling
        .replace("\"gone\"", "\"m\"")
        .replace("\"default_model\": \"m\"", "\"default_model\": \"x\"");
    assert!(ModelTable::parse(&no_default).is_err());
}
