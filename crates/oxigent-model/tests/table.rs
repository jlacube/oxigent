//! Module-level part of C001-TC-008 (C001-T-010): the compiled model table validates against
//! C001-IF-015, every alias resolves to its model ID, a non-alias value passes unchanged, and no
//! model gives the table's default. The scenarios C001-TS-02023 to C001-TS-02025 run in the
//! C001-T-115 extension (`crates/oxigent-it/tests/model_selection.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/src/schema.rs"]
mod schema;

use oxigent_model::table::{DisabledThinking, Effort, ModelTable, PriorRead};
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
    // C001-IF-015 `reviewed` (Q-modeltable-01, defect D-002); C001-DOD-035.
    let value: Value = serde_json::from_str(DATA).expect("JSON");
    let reviewed = value["reviewed"].as_str().expect("reviewed is set");
    assert!(reviewed.starts_with("2026-"), "{reviewed}");
    assert_eq!(table().reviewed(), Some(reviewed));
    let readme = include_str!("../data/README.md");
    assert!(readme.contains("`reviewed`"), "README points to the field");
}

/// C001-TS-02099: the release table and its variants against the revised model-table schema.
#[test]
fn ts_02099_model_table_variants_against_the_schema() {
    let schemas = schema::Schemas::published().expect("schemas/v1 loads");
    let released: Value = serde_json::from_str(DATA).expect("JSON");
    let check = |case: &str, value: &Value, accepted: bool| {
        let outcome = schemas.validate("model-table.schema.json", value);
        assert_eq!(outcome.is_ok(), accepted, "{case}: {outcome:?}");
    };
    check("as released", &released, true);

    let mut with_date = released.clone();
    with_date["reviewed"] = Value::from("2026-12-02");
    check("with the review date", &with_date, true);

    let mut without_date = released.clone();
    without_date
        .as_object_mut()
        .expect("object")
        .remove("reviewed");
    check("without the review date", &without_date, true);

    let mut other_format = released.clone();
    other_format["reviewed"] = Value::from("02/12/2026");
    check("with a review date in another format", &other_format, false);

    let mut tiers_no_prices = released.clone();
    let model = tiers_no_prices["models"]["claude-haiku-5-5"]
        .as_object_mut()
        .expect("model");
    model.remove("prices");
    model.insert(
        "price_tiers".into(),
        serde_json::json!([{"above_prompt_tokens": 100_000, "input": 0.5, "output": 2.5}]),
    );
    check(
        "with price tiers but no base prices",
        &tiers_no_prices,
        false,
    );

    let mut odd_rule = released;
    odd_rule["models"]["claude-opus-4-6"]["thinking"] =
        serde_json::json!({"adaptive": true, "enabled": true, "disabled": "sometimes"});
    check(
        "with a disabled-thinking rule outside the set",
        &odd_rule,
        false,
    );
}

#[test]
fn the_parser_refuses_what_the_schema_refuses() {
    let model = |extra: &str| {
        format!(
            r#"{{"version": 1, "default_model": "m",
            "aliases": {{"opus": "m", "sonnet": "m", "haiku": "m"}},
            "models": {{"m": {{"context_window": 1, "max_output_tokens": 1,
                "thinking": {{"adaptive": false, "enabled": false}}, "effort": [],
                "prior_read": "required"{extra}}}}}}}"#
        )
    };
    let prices = r#", "prices": {"input": 1, "output": 5, "cache_read": 0.1,
        "cache_write_5m": 1.25, "web_search_per_1000": 10}"#;
    assert!(ModelTable::parse(&model("")).is_ok());
    assert!(ModelTable::parse(&model(prices)).is_ok());
    let tiers = |list: &str| format!(r#", "price_tiers": [{list}]"#);
    let one = r#"{"above_prompt_tokens": 100, "input": 2, "output": 10}"#;
    let two = r#"{"above_prompt_tokens": 200, "input": 3, "output": 15}"#;
    // Tiers without base prices (dependentRequired).
    assert!(ModelTable::parse(&model(&tiers(one))).is_err());
    // Thresholds ascending and unique.
    assert!(
        ModelTable::parse(&model(&format!(
            "{prices}{}",
            tiers(&format!("{one}, {two}"))
        )))
        .is_ok()
    );
    assert!(
        ModelTable::parse(&model(&format!(
            "{prices}{}",
            tiers(&format!("{two}, {one}"))
        )))
        .is_err()
    );
    assert!(
        ModelTable::parse(&model(&format!(
            "{prices}{}",
            tiers(&format!("{one}, {one}"))
        )))
        .is_err()
    );
    let zero = r#"{"above_prompt_tokens": 0, "input": 2, "output": 10}"#;
    assert!(ModelTable::parse(&model(&format!("{prices}{}", tiers(zero)))).is_err());
}

#[test]
fn the_release_table_carries_the_haiku_5_5_prompt_length_tier() {
    // Anthropic pricing page, checked 2026-12-02: Haiku 5.5 costs 0.10 / 0.50 USD per million
    // input / output tokens up to 100 000 prompt tokens and 0.50 / 2.50 above.
    let table = table();
    let id = "claude-haiku-5-5";
    let base = *table.prices(id).expect("priced");
    assert_eq!(table.prices_for_prompt(id, 100_000), Some(base));
    let above = table.prices_for_prompt(id, 100_001).expect("priced");
    assert!((above.input - 0.5).abs() < 1e-12, "{above:?}");
    assert!((above.output - 2.5).abs() < 1e-12, "{above:?}");
    // Cache and web-search prices stay those of `prices` (C001-IF-015).
    assert!((above.cache_read - base.cache_read).abs() < 1e-12);
    assert!((above.cache_write_5m - base.cache_write_5m).abs() < 1e-12);
    assert!((above.web_search_per_1000 - base.web_search_per_1000).abs() < 1e-12);
    // A model without tiers keeps its base prices at any prompt length.
    let opus = table.resolve("opus");
    assert_eq!(
        table.prices_for_prompt(opus, 900_000),
        table.prices(opus).copied()
    );
    assert_eq!(table.prices_for_prompt("claude-not-in-table", 1), None);
}

#[test]
fn the_tier_with_the_highest_threshold_below_the_prompt_applies() {
    let text = r#"{"version": 1, "default_model": "m",
        "aliases": {"opus": "m", "sonnet": "m", "haiku": "m"},
        "models": {"m": {"context_window": 1, "max_output_tokens": 1,
            "thinking": {"adaptive": false, "enabled": false}, "effort": [],
            "prior_read": "required",
            "prices": {"input": 1, "output": 5, "cache_read": 0.1,
                "cache_write_5m": 1.25, "web_search_per_1000": 10},
            "price_tiers": [{"above_prompt_tokens": 100, "input": 2, "output": 10},
                            {"above_prompt_tokens": 200, "input": 3, "output": 15}]}}}"#;
    let table = ModelTable::parse(text).expect("valid");
    let input = |n| table.prices_for_prompt("m", n).expect("priced").input;
    assert!((input(0) - 1.0).abs() < 1e-12);
    assert!((input(100) - 1.0).abs() < 1e-12);
    assert!((input(101) - 2.0).abs() < 1e-12);
    assert!((input(200) - 2.0).abs() < 1e-12);
    assert!((input(201) - 3.0).abs() < 1e-12);
}

#[test]
fn the_release_table_carries_the_disabled_thinking_rules() {
    // Anthropic "Troubleshooting thinking" page, checked 2026-12-02.
    let table = table();
    for id in [
        "claude-fable-5-2",
        "claude-fable-5-1",
        "claude-fable-5",
        "claude-opus-5-5",
        "claude-sonnet-5-5",
    ] {
        assert_eq!(
            table.disabled_thinking(id),
            DisabledThinking::Rejected,
            "{id}"
        );
    }
    for id in ["claude-opus-5", "claude-haiku-5-5"] {
        assert_eq!(
            table.disabled_thinking(id),
            DisabledThinking::UpToEffortHigh,
            "{id}"
        );
    }
    for id in [
        "claude-opus-4-8",
        "claude-opus-4-7",
        "claude-opus-4-6",
        "claude-sonnet-5", // written as "accepted"
        "claude-sonnet-4-6",
        "claude-haiku-4-5",
        "claude-not-in-table",
    ] {
        assert_eq!(
            table.disabled_thinking(id),
            DisabledThinking::Accepted,
            "{id}"
        );
    }
}

#[test]
fn disabled_thinking_is_sent_by_the_rule_and_the_effort() {
    let table = table();
    for effort in [
        None,
        Some(Effort::Low),
        Some(Effort::High),
        Some(Effort::Max),
    ] {
        assert!(table.sends_disabled_thinking("claude-opus-4-8", effort));
        assert!(table.sends_disabled_thinking("claude-not-in-table", effort));
        assert!(!table.sends_disabled_thinking("claude-opus-5-5", effort));
    }
    for (effort, sent) in [
        (None, true),
        (Some(Effort::Low), true),
        (Some(Effort::Medium), true),
        (Some(Effort::High), true),
        (Some(Effort::Xhigh), false),
        (Some(Effort::Max), false),
    ] {
        assert_eq!(
            table.sends_disabled_thinking("claude-haiku-5-5", effort),
            sent,
            "{effort:?}"
        );
    }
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
