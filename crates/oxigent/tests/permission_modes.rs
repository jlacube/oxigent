//! C001-TC-040 scenarios of C001-T-042 that need only the options and a `Client`: C001-TS-0701
//! (each mode of the slice starts a query) and C001-TS-0719 (the returned mode is the one in
//! effect), with the status message of a change (C001-REQ-0712) and the refused switch to
//! `bypassPermissions` (C001-REQ-0713). They live in the facade's tests because they drive the
//! options and `Client`, which `oxigent-core` tests cannot depend on; the module-level part is
//! `crates/oxigent-core/tests/modes.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::PathBuf;
use std::time::Duration;

use futures_util::StreamExt;
use oxigent::{
    Client, Error, Message, MessageStream, Options, PermissionMode, SystemMessage, query,
};
use oxigent_it::mock_api::{MockApi, Response, fixtures};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oxigent-modes-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn options(api: &MockApi, name: &str) -> oxigent::OptionsBuilder {
    Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(temp_dir(name))
        .api_key("sk-ant-test")
        .base_url(api.base_url())
}

fn modes() -> [PermissionMode; 4] {
    [
        PermissionMode::Default,
        PermissionMode::AcceptEdits,
        PermissionMode::DontAsk,
        PermissionMode::BypassPermissions,
    ]
}

#[tokio::test]
async fn permission_modes_each_mode_of_the_slice_starts_a_query_ts_0701() {
    for mode in modes() {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(fixtures::TEXT));
        let options = options(&api, "start")
            .allow_bypass_permissions(true)
            .permission_mode(mode.clone())
            .build()
            .unwrap_or_else(|e| panic!("{mode:?}: {e}"));
        let messages: Vec<_> = query("Hi", options).collect().await;
        assert!(messages.iter().all(Result::is_ok), "{mode:?}: {messages:?}");
        assert_eq!(api.requests().len(), 1, "{mode:?}: the first model request");
        match messages.first() {
            Some(Ok(Message::System(SystemMessage::Init(init)))) => {
                assert_eq!(
                    init.permission_mode, mode,
                    "the init message reports the mode"
                );
            }
            other => panic!("{mode:?}: init first: {other:?}"),
        }
    }
}

#[tokio::test]
async fn permission_modes_bypass_needs_the_opt_in_at_build() {
    let api = MockApi::start().await.unwrap();
    let error = options(&api, "optin")
        .permission_mode(PermissionMode::BypassPermissions)
        .build()
        .expect_err("refused without the opt-in");
    assert_eq!(error.code(), "ERR-PERM-001");
    let error = options(&api, "other")
        .permission_mode(PermissionMode::Other("plan".to_owned()))
        .build()
        .expect_err("outside the slice");
    assert!(matches!(error, Error::Config(_)), "{error:?}");
}

/// Reads the stream until a status message arrives; returns its permission mode.
async fn next_status(stream: &mut MessageStream) -> Option<PermissionMode> {
    loop {
        match tokio::time::timeout(Duration::from_secs(5), stream.next()).await {
            Ok(Some(Ok(Message::System(SystemMessage::Status(status))))) => {
                return status.permission_mode;
            }
            Ok(Some(Ok(_))) => {}
            other => panic!("a status message: {other:?}"),
        }
    }
}

#[tokio::test]
async fn permission_modes_the_returned_mode_is_the_one_in_effect_ts_0719() {
    let rows = [
        (PermissionMode::Default, PermissionMode::AcceptEdits),
        (PermissionMode::AcceptEdits, PermissionMode::DontAsk),
        (PermissionMode::Default, PermissionMode::Default),
    ];
    for (from, to) in rows {
        let api = MockApi::start().await.unwrap();
        let (client, mut stream) = Client::connect(
            options(&api, "switch")
                .permission_mode(from.clone())
                .build()
                .unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(client.set_permission_mode(to.clone()).await.unwrap(), to);
        if from != to {
            // C001-REQ-0712: a change is announced with the new mode.
            assert_eq!(next_status(&mut stream).await, Some(to.clone()));
        }
        client.close().await.unwrap();
        let rest: Vec<_> = stream.collect().await;
        assert!(
            !rest
                .iter()
                .any(|m| matches!(m, Ok(Message::System(SystemMessage::Status(_))))),
            "{from:?} -> {to:?}: no further status message: {rest:?}"
        );
    }
}

#[tokio::test]
async fn permission_modes_a_refused_switch_keeps_the_current_mode() {
    let api = MockApi::start().await.unwrap();
    let (client, mut stream) = Client::connect(options(&api, "refused").build().unwrap())
        .await
        .unwrap();
    let error = client
        .set_permission_mode(PermissionMode::BypassPermissions)
        .await
        .expect_err("no opt-in");
    assert_eq!(error.code(), "ERR-PERM-001");
    let error = client
        .set_permission_mode(PermissionMode::Other("plan".to_owned()))
        .await
        .expect_err("outside the slice");
    assert!(matches!(error, Error::Config(_)), "{error:?}");
    // The mode is still `default`: switching to it changes nothing and announces nothing.
    assert_eq!(
        client
            .set_permission_mode(PermissionMode::Default)
            .await
            .unwrap(),
        PermissionMode::Default
    );
    assert_eq!(
        client
            .set_permission_mode(PermissionMode::DontAsk)
            .await
            .unwrap(),
        PermissionMode::DontAsk
    );
    assert_eq!(
        next_status(&mut stream).await,
        Some(PermissionMode::DontAsk)
    );
    client.close().await.unwrap();
    assert!(matches!(
        client.set_permission_mode(PermissionMode::Default).await,
        Err(Error::SessionClosed)
    ));
}

#[tokio::test]
async fn permission_modes_an_opted_in_client_can_switch_to_bypass() {
    let api = MockApi::start().await.unwrap();
    let (client, mut stream) = Client::connect(
        options(&api, "bypass")
            .allow_bypass_permissions(true)
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    let result = client
        .set_permission_mode(PermissionMode::BypassPermissions)
        .await;
    if oxigent_core::permission::root::running_as_root() {
        assert_eq!(result.unwrap_err().code(), "ERR-PERM-002");
    } else {
        assert_eq!(result.unwrap(), PermissionMode::BypassPermissions);
        assert_eq!(
            next_status(&mut stream).await,
            Some(PermissionMode::BypassPermissions)
        );
    }
    client.close().await.unwrap();
}

// ---- C001-T-121: the query-start scenarios of C001-TC-040 as written ----------------------------
// The other C001-T-121 scenarios run in `crates/oxigent-core/tests/modes.rs`.

/// Builds `builder` and starts a query; returns the error of either step, the typed error the
/// application sees when it starts the query.
async fn start_error(builder: oxigent::OptionsBuilder) -> Error {
    let options = match builder.build() {
        Ok(options) => options,
        Err(error) => return error,
    };
    let mut stream = query("Hi", options);
    match stream.next().await {
        Some(Err(error)) => error,
        other => panic!("the query fails at start: {other:?}"),
    }
}

#[tokio::test]
async fn permission_modes_a_mode_outside_the_slice_is_rejected_ts_0702() {
    for value in ["plan", "auto", "Default"] {
        let api = MockApi::start().await.unwrap();
        let settings = format!(r#"{{"permissions":{{"defaultMode":"{value}"}}}}"#);
        let error = start_error(options(&api, "ts0702").settings_json(settings)).await;
        assert_eq!(error.code(), "ERR-CFG-012", "{value}: {error:?}");
        assert!(api.requests().is_empty(), "{value}: no model request");
    }
}

#[tokio::test]
async fn permission_modes_bypass_requested_without_the_opt_in_ts_0713() {
    for programmatic in [false, true] {
        let api = MockApi::start().await.unwrap();
        let builder = options(&api, "ts0713");
        let builder = if programmatic {
            builder.settings_json(r#"{"permissions":{"defaultMode":"bypassPermissions"}}"#)
        } else {
            builder.permission_mode(PermissionMode::BypassPermissions)
        };
        let error = start_error(builder).await;
        assert_eq!(
            error.code(),
            "ERR-PERM-001",
            "programmatic {programmatic}: {error:?}"
        );
        assert!(api.requests().is_empty());
    }
}

#[tokio::test]
async fn linux_root_permission_modes_bypass_as_root_ts_0714() {
    if !oxigent_core::permission::root::running_as_root() {
        eprintln!(
            "not running as user ID 0: C001-TS-0714 runs in the test-linux-root job; its macOS row needs a root runner and is skipped"
        );
        return;
    }
    // Linux row: the permission-mode option; the user-file row (macOS in the scenario) runs on
    // the same root runner, as the mechanism is the same.
    for user_file in [false, true] {
        let api = MockApi::start().await.unwrap();
        let storage = temp_dir(&format!("ts0714-store-{user_file}"));
        let builder = options(&api, "ts0714").allow_bypass_permissions(true);
        let builder = if user_file {
            std::fs::write(
                storage.join("settings.json"),
                r#"{"permissions":{"defaultMode":"bypassPermissions"}}"#,
            )
            .unwrap();
            builder
                .storage_dir(&storage)
                .setting_sources([oxigent::SettingSource::User])
        } else {
            builder.permission_mode(PermissionMode::BypassPermissions)
        };
        let error = start_error(builder).await;
        assert_eq!(
            error.code(),
            "ERR-PERM-002",
            "user file {user_file}: {error:?}"
        );
        assert!(api.requests().is_empty());
    }
}
