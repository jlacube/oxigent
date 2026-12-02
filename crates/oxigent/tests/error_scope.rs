//! C001-T-132: the scope of the one error enum (C001-IF-001 §13; Q-errscope-01, defect D-003).
//! C001-TS-01109: a `ProtocolError` and a `RuleParseError` of the items `oxigent` re-exports from
//! `oxigent-protocol` convert into `oxigent::Error` with `?` in an application function written
//! against the public API only. C001-TS-01087 runs in the `doc` job (`scripts/ci/signature-sheets`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use oxigent::{ConfigErrorKind, Error, Message, PermissionRule};

/// An application function: parses a message and applies `?`.
fn read_message() -> Result<(), Error> {
    let _message = Message::from_json(serde_json::json!([1, 2]))?;
    Ok(())
}

/// An application function: parses a rule and applies `?`.
fn read_rule() -> Result<(), Error> {
    let _rule: PermissionRule = "Bash(".parse()?;
    Ok(())
}

#[test]
fn ts_01109_a_protocol_error_converts_into_error_protocol() {
    let reason = Message::from_json(serde_json::json!([1, 2]))
        .expect_err("not a message")
        .reason;
    let error = read_message().expect_err("fails");
    assert!(matches!(error, Error::Protocol(_)), "{error:?}");
    assert_eq!(error.code(), "ERR-INP-002");
    assert_eq!(error.to_string(), format!("invalid message JSON: {reason}"));
}

#[test]
fn ts_01109_a_rule_parse_error_converts_into_error_config() {
    let reason = "Bash("
        .parse::<PermissionRule>()
        .expect_err("bad rule")
        .reason;
    let error = read_rule().expect_err("fails");
    let Error::Config(config) = &error else {
        panic!("{error:?}")
    };
    assert_eq!(config.option, "permission_rule");
    assert_eq!(
        config.kind,
        ConfigErrorKind::InvalidRule {
            rule: "Bash(".to_owned(),
            reason: reason.clone(),
        }
    );
    assert_eq!(error.code(), "ERR-CFG-011");
    assert_eq!(
        error.to_string(),
        format!("invalid permission rule Bash(: {reason}")
    );
}
