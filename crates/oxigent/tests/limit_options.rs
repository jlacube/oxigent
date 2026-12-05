//! C001-TC-027 (C001-T-029), the option rows: max-turns and budget values and prices when a budget
//! is set, checked when the options are built (C001-REQ-0135, C001-REQ-0136). C001-TS-01066 to
//! C001-TS-01069. The runtime rows of C001-TC-027 run in `crates/oxigent-core/tests/limits.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use oxigent::{ConfigErrorKind, Error, Options, OptionsBuilder};

fn builder() -> OptionsBuilder {
    Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(std::env::temp_dir())
}

fn config(error: Error) -> oxigent::ConfigError {
    match error {
        Error::Config(c) => c,
        other => panic!("a configuration error: {other:?}"),
    }
}

#[test]
fn ts_01066_invalid_limit_values_are_rejected() {
    let error = config(builder().max_turns(0).build().expect_err("max_turns 0"));
    assert_eq!(error.option, "max_turns");
    for value in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let error = config(
            builder()
                .max_budget_usd(value)
                .build()
                .expect_err("rejected"),
        );
        assert_eq!(error.option, "max_budget_usd", "{value}");
        assert!(error.to_string().contains("max_budget_usd"), "{error}");
    }
}

#[test]
fn ts_01067_the_smallest_valid_limits_are_accepted() {
    builder()
        .max_turns(1)
        .max_budget_usd(0.000_001)
        .build()
        .unwrap();
}

#[test]
fn ts_01068_a_budget_with_an_unpriced_model_names_that_model() {
    let error = config(
        builder()
            .max_budget_usd(1.0)
            .model("gateway-model-x")
            .build()
            .expect_err("unpriced model in use"),
    );
    assert_eq!(
        error.kind,
        ConfigErrorKind::MissingPrice {
            model: "gateway-model-x".into()
        }
    );
    assert!(error.to_string().contains("gateway-model-x"));
    let error = config(
        builder()
            .max_budget_usd(1.0)
            .fallback_models(["gateway-model-y"])
            .build()
            .expect_err("unpriced fallback"),
    );
    assert_eq!(
        error.kind,
        ConfigErrorKind::MissingPrice {
            model: "gateway-model-y".into()
        }
    );
}

#[test]
fn ts_01069_no_budget_with_an_unpriced_model_is_accepted() {
    builder().model("gateway-model-x").build().unwrap();
}
