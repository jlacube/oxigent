//! C001-TS-0827 (C001-T-033): invalid programmatic settings fail the query with the typed
//! invalid-settings error before any model request (C001-REQ-0821); with the typed `Settings`
//! value, the invalid-rule and bypass errors of the programmatic layer and the redacting `Debug`.
//! The module-level part of C001-TC-031 is `crates/oxigent-core/tests/settings_validate.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use futures_util::StreamExt;
use oxigent::{Error, Options, PermissionMode, PermissionRule, Settings, query};
use oxigent_it::mock_api::{MockApi, Response, fixtures};

#[tokio::test]
async fn settings_validate_invalid_programmatic_settings_ts_0827() {
    for value in [
        r#"{"permissions":"#,
        r#"{"model":42}"#,
        r#"{"permissions":{"allow":"Bash(ls)"}}"#,
        r#"{"permissions":{"defaultMode":"yolo"}}"#,
        r#"{"autoCompactWindow":99999}"#,
    ] {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(fixtures::TEXT));
        let built = Options::builder()
            .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
            .persist_session(false)
            .cwd(std::env::temp_dir())
            .api_key("sk-ant-test")
            .base_url(api.base_url())
            .settings_json(value)
            .build();
        let error = built.expect_err(value);
        assert_eq!(error.code(), "ERR-CFG-012", "{value}: {error}");
        assert_eq!(api.requests().len(), 0, "{value}: no model request");
    }
}

#[tokio::test]
async fn settings_validate_valid_programmatic_settings_start_the_query() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(fixtures::TEXT));
    let options = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(std::env::temp_dir())
        .api_key("sk-ant-test")
        .base_url(api.base_url())
        .settings_json(r#"{"permissions":{"deny":["Bash(make *)"]},"unknownKey":true}"#)
        .build()
        .unwrap();
    let messages: Vec<_> = query("Hi", options).collect().await;
    assert!(messages.iter().all(Result::is_ok));
    assert_eq!(api.requests().len(), 1);
}

#[test]
fn settings_validate_programmatic_rules_and_modes() {
    let b = || {
        Options::builder()
            .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
            .persist_session(false)
            .cwd(std::env::temp_dir())
    };
    // A rule that does not parse is the invalid-rule error (C001-REQ-0725, C001-TS-0734 row 3).
    let error = b()
        .settings_json(r#"{"permissions":{"deny":["Read(//a)(//b)"]}}"#)
        .build()
        .unwrap_err();
    assert_eq!(error.code(), "ERR-CFG-011");
    assert!(error.to_string().contains("Read(//a)(//b)"), "{error}");
    // An allow rule with a star in the tool name is ignored, not an error (C001-TS-0729).
    b().settings_json(r#"{"permissions":{"allow":["Web*"]}}"#)
        .build()
        .unwrap();
    // bypassPermissions needs the opt-in (C001-REQ-0707).
    let error = b()
        .settings_json(r#"{"permissions":{"defaultMode":"bypassPermissions"}}"#)
        .build()
        .unwrap_err();
    assert_eq!(error.code(), "ERR-PERM-001");
    // The typed value goes through the same validation; the last call wins.
    let mut settings = Settings::default();
    settings
        .permissions
        .deny
        .push("Bash(rm *)".parse::<PermissionRule>().unwrap());
    settings.permissions.default_mode = Some(PermissionMode::Other("plan".to_owned()));
    assert!(matches!(
        b().settings(settings.clone()).build(),
        Err(Error::Config(_))
    ));
    settings.permissions.default_mode = Some(PermissionMode::DontAsk);
    b().settings(settings.clone()).build().unwrap();
    b().settings_json("{").settings(settings).build().unwrap();
    assert!(
        b().settings(Settings::default())
            .settings_json("{")
            .build()
            .is_err()
    );
}

#[test]
fn settings_validate_debug_redacts_env_values_and_the_key_helper() {
    let mut settings = Settings::default();
    settings
        .env
        .insert("ANTHROPIC_API_KEY".to_owned(), "sk-secret-value".to_owned());
    settings.api_key_helper = Some("print-key --token hunter2".to_owned());
    let text = format!("{settings:?}");
    assert!(text.contains("ANTHROPIC_API_KEY"), "{text}");
    assert!(!text.contains("sk-secret-value"), "{text}");
    assert!(!text.contains("hunter2"), "{text}");
}
