//! C001-T-034 scenarios that start a query: C001-TS-02088, C001-TS-02080, C001-TS-0812,
//! C001-TS-0813, C001-TS-0816, C001-TS-0817 and C001-TS-0819. Unrecognised model IDs pass
//! through the model table unchanged (C001-REQ-0217), so the request names them as written. The
//! module-level part is `crates/oxigent-core/tests/settings_merge.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use futures_util::StreamExt;
use oxigent::{
    Diagnostic, DiagnosticLevel, Message, Options, OptionsBuilder, PermissionMode, SettingSource,
    SystemMessage, query,
};
use oxigent_it::mock_api::{MockApi, Response, fixtures};
use serde_json::{Value, json};

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-merge-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

fn write(path: &Path, value: &Value) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, value.to_string()).unwrap();
}

/// A project directory and a storage directory.
struct Fixture {
    cwd: PathBuf,
    storage: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        Self {
            cwd: temp(&format!("{name}-proj")),
            storage: temp(&format!("{name}-store")),
        }
    }

    fn user(&self, value: Value) -> &Self {
        write(&self.storage.join("settings.json"), &value);
        self
    }

    fn project(&self, value: Value) -> &Self {
        write(&self.cwd.join(".claude").join("settings.json"), &value);
        self
    }

    fn local(&self, value: Value) -> &Self {
        write(
            &self.cwd.join(".claude").join("settings.local.json"),
            &value,
        );
        self
    }

    fn saved(&self, value: Value) -> &Self {
        let canonical = oxigent_core::store::key::canonical_path(&self.cwd).unwrap();
        let dir =
            oxigent_core::store::key::project_dir_blocking(&self.storage, &canonical).unwrap();
        write(&dir.join("permissions.json"), &value);
        self
    }

    fn options(&self, api: &MockApi) -> OptionsBuilder {
        Options::builder()
            .cwd(&self.cwd)
            .storage_dir(&self.storage)
            .api_key("sk-ant-test")
            .base_url(api.base_url())
            .setting_sources([
                SettingSource::User,
                SettingSource::Project,
                SettingSource::Local,
            ])
    }
}

async fn first_model(api: &MockApi, options: Options) -> (String, Vec<Message>) {
    api.push(Response::sse(fixtures::TEXT));
    let messages: Vec<Message> = query("Hi", options)
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .map(|m| m.unwrap())
        .collect();
    let model = api.requests()[0].body["model"].as_str().unwrap().to_owned();
    (model, messages)
}

#[tokio::test]
async fn settings_merge_precedence_of_the_model_key_ts_0812() {
    for (n, expected) in [
        (1, "m-user"),
        (2, "m-project"),
        (3, "m-local"),
        (4, "m-saved"),
        (5, "m-prog"),
    ] {
        let f = Fixture::new("ts0812");
        f.user(json!({"model": "m-user"}));
        if n >= 2 {
            f.project(json!({"model": "m-project"}));
        }
        if n >= 3 {
            f.local(json!({"model": "m-local"}));
        }
        if n >= 4 {
            f.saved(json!({"model": "m-saved"}));
        }
        let api = MockApi::start().await.unwrap();
        let mut options = f.options(&api);
        if n >= 5 {
            options = options.settings_json(r#"{"model":"m-prog"}"#);
        }
        let (model, _) = first_model(&api, options.build().unwrap()).await;
        assert_eq!(model, expected, "{n} layers");
    }
}

#[tokio::test]
async fn settings_merge_dedicated_options_win_ts_0813() {
    let f = Fixture::new("ts0813");
    f.local(json!({"model": "m-file", "permissions": {"defaultMode": "acceptEdits"}}));
    let api = MockApi::start().await.unwrap();
    let options = f
        .options(&api)
        .settings_json(r#"{"model":"m-file","permissions":{"defaultMode":"acceptEdits"}}"#)
        .model("m-opt")
        .permission_mode(PermissionMode::Default)
        .build()
        .unwrap();
    let (model, messages) = first_model(&api, options).await;
    assert_eq!(model, "m-opt");
    // The mode option wins too: a Write call would reach the callback in `default`.
    let Message::System(SystemMessage::Init(init)) = &messages[0] else {
        panic!("init first")
    };
    assert_eq!(init.permission_mode, PermissionMode::Default);
    // Without the option, the programmatic layer's mode applies.
    let api = MockApi::start().await.unwrap();
    let options = f
        .options(&api)
        .settings_json(r#"{"permissions":{"defaultMode":"acceptEdits"}}"#)
        .build()
        .unwrap();
    let (_, messages) = first_model(&api, options).await;
    let Message::System(SystemMessage::Init(init)) = &messages[0] else {
        panic!("init first")
    };
    assert_eq!(init.permission_mode, PermissionMode::AcceptEdits);
}

#[tokio::test]
async fn settings_merge_unknown_keys_have_no_effect_and_no_warning_ts_0816() {
    let f = Fixture::new("ts0816");
    f.user(json!({"model": "m-user", "statusLine": {"type": "command"}, "enabledPlugins": {"x": true}, "cleanupPeriodDays": 1}));
    let api = MockApi::start().await.unwrap();
    let seen: Arc<Mutex<Vec<Diagnostic>>> = Arc::default();
    let sink = Arc::clone(&seen);
    let options = f
        .options(&api)
        .diagnostics(move |d: &Diagnostic| sink.lock().unwrap().push(d.clone()))
        .build()
        .unwrap();
    let (model, _) = first_model(&api, options).await;
    assert_eq!(model, "m-user");
    // No warning for the unknown keys. The fixture's model "m-user" has no price, so the session
    // warns about that (C001-REQ-0234), which is not a warning about the keys: since D-061 a
    // request is priced by the model it was sent to, not by the mock answer's model.
    let seen = seen.lock().unwrap();
    let warnings: Vec<_> = seen
        .iter()
        .filter(|d| d.level <= DiagnosticLevel::Warning)
        .filter(|d| d.known_code() != Some(oxigent::DiagnosticCode::ModelPriceMissing))
        .collect();
    assert!(warnings.is_empty(), "no warning: {warnings:?}");
}

#[tokio::test]
async fn settings_merge_a_hooks_key_runs_nothing_ts_0817() {
    let f = Fixture::new("ts0817");
    let marker = f.storage.join("hook-ran");
    let command = format!("touch {}", marker.display());
    f.project(json!({"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": command}]}]}}));
    let api = MockApi::start().await.unwrap();
    first_model(&api, f.options(&api).build().unwrap()).await;
    assert!(!marker.exists(), "the hooks key is not honoured");
}

#[tokio::test]
async fn settings_merge_env_redirects_environment_derived_configuration_ts_0819() {
    let f = Fixture::new("ts0819");
    let wrong = MockApi::start().await.unwrap();
    let right = MockApi::start().await.unwrap();
    right.push(Response::sse(fixtures::TEXT));
    f.user(json!({"env": {"ANTHROPIC_BASE_URL": right.base_url()}}));
    let options = Options::builder()
        .cwd(&f.cwd)
        .storage_dir(&f.storage)
        .api_key("sk-ant-test")
        .setting_sources([SettingSource::User])
        .build()
        .unwrap();
    let messages: Vec<_> = query("Hi", options).collect().await;
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    assert_eq!(
        right.requests().len(),
        1,
        "the env key's base URL receives the request"
    );
    assert_eq!(wrong.requests().len(), 0);
}

#[tokio::test]
async fn settings_merge_env_values_pass_the_start_checks_ts_02088_ts_02080() {
    let rows = [
        (
            json!({"env": {"HTTPS_PROXY": "proxy.local:3128"}}),
            "ERR-CFG-021",
            "HTTPS_PROXY",
        ),
        (
            json!({"env": {"ANTHROPIC_BASE_URL": "gateway.local"}}),
            "ERR-CFG-016",
            "gateway.local",
        ),
    ];
    for (user, code, naming) in rows {
        let f = Fixture::new("start");
        f.user(user);
        let api = MockApi::start().await.unwrap();
        let options = Options::builder()
            .cwd(&f.cwd)
            .storage_dir(&f.storage)
            .api_key("sk-ant-test")
            .setting_sources([SettingSource::User])
            .build()
            .unwrap();
        let items: Vec<_> = query("Hi", options).collect().await;
        assert_eq!(items.len(), 1, "{code}: the first and only item");
        let error = items[0].as_ref().unwrap_err();
        assert_eq!(error.code(), code, "{error}");
        assert!(error.to_string().contains(naming), "{error}");
        assert_eq!(api.requests().len(), 0, "no request");
    }
}
