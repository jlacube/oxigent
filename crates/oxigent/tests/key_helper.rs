//! C001-T-050: the key helper through `query()` and the mock Messages API server (C001-REQ-0207
//! to C001-REQ-0210), the key-helper rows of the credential scenarios of C001-TC-015 (C001-TS-02004
//! to C001-TS-02006, C001-TS-02011, C001-TS-02068, C001-TS-02069) and the key-helper row of
//! C001-TS-01054.
//!
//! The helper commands keep their own run count in a file of the working directory. The
//! scenarios that name process environment variables (`ANTHROPIC_AUTH_TOKEN`,
//! `ANTHROPIC_API_KEY`, `HELPER_SECRET`) run in a child test process whose environment the parent
//! sets: the parent removes the host's credential variables, so a real key never reaches a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use futures_util::StreamExt;
use oxigent::{Diagnostic, Message, Options, SettingSource, SystemMessage, query};
use oxigent_core::store::key::canonical_path;
use oxigent_core::trust::remember;
use oxigent_it::mock_api::{MockApi, Response, fixtures};
use serde_json::{Value, json};

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-helper-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

/// A helper command that counts its runs in `runs` and then runs `body`.
fn counted(body: &str) -> String {
    format!("echo x >> runs; {body}")
}

/// A helper whose output depends on its run number `$n`.
fn numbered(body: &str) -> String {
    format!("n=$(( $(cat runs 2>/dev/null | wc -l) + 1 )); echo x >> runs; {body}")
}

fn runs(cwd: &Path) -> usize {
    std::fs::read_to_string(cwd.join("runs"))
        .map(|s| s.lines().count())
        .unwrap_or(0)
}

fn builder(cwd: &Path, api: &MockApi) -> oxigent::OptionsBuilder {
    Options::builder()
        .cwd(cwd)
        .storage_dir(cwd.join(".store"))
        .base_url(api.base_url())
}

async fn collect(options: Options) -> Vec<Message> {
    query("Hi", options)
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .map(|m| m.unwrap())
        .collect()
}

fn result(messages: &[Message]) -> Value {
    match messages.last() {
        Some(Message::Result(r)) => serde_json::to_value(r).unwrap(),
        other => panic!("a result last: {other:?}"),
    }
}

fn key_of(api: &MockApi, n: usize) -> Option<String> {
    api.requests()[n].header("x-api-key").map(str::to_owned)
}

#[tokio::test]
async fn key_helper_output_with_surrounding_whitespace_ts_02014() {
    let cwd = temp("ts02014");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(fixtures::TOOL_USE));
    api.push(Response::sse(fixtures::TEXT));
    let options = builder(&cwd, &api)
        .key_helper(counted(r"printf '  key-from-helper\n'"))
        .build()
        .unwrap();
    collect(options).await;
    assert_eq!(api.requests().len(), 2, "a session of two requests");
    assert_eq!(runs(&cwd), 1, "the helper ran exactly once");
    for n in 0..2 {
        assert_eq!(
            key_of(&api, n).as_deref(),
            Some("key-from-helper"),
            "request {n}"
        );
    }
}

#[cfg(windows)]
#[tokio::test]
async fn gitbash_the_helper_runs_through_git_bash_ts_02015() {
    let cwd = temp("ts02015");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(fixtures::TEXT));
    collect(
        builder(&cwd, &api)
            .key_helper("echo key-win")
            .build()
            .unwrap(),
    )
    .await;
    assert_eq!(key_of(&api, 0).as_deref(), Some("key-win"));
}

#[tokio::test]
async fn key_helper_401_and_403_are_refreshed_quietly_ts_02017() {
    for (status, error_type) in [(401, "authentication_error"), (403, "permission_error")] {
        let cwd = temp("ts02017");
        let api = MockApi::start().await.unwrap();
        api.push(Response::error(status, error_type, "rejected"));
        api.push(Response::sse(fixtures::TEXT));
        let options = builder(&cwd, &api)
            .key_helper(numbered(r#"echo "key-$n""#))
            .build()
            .unwrap();
        let messages = collect(options).await;
        assert_eq!(runs(&cwd), 2, "{status}");
        assert_eq!(key_of(&api, 1).as_deref(), Some("key-2"), "{status}");
        assert!(
            !messages
                .iter()
                .any(|m| matches!(m, Message::System(SystemMessage::ApiRetry(_)))),
            "{status}: no API retry message"
        );
        assert_eq!(result(&messages)["subtype"], "success", "{status}");
    }
}

#[tokio::test]
async fn key_helper_refresh_stops_after_2_resends_ts_02018() {
    let cwd = temp("ts02018");
    let api = MockApi::start().await.unwrap();
    for _ in 0..5 {
        api.push(Response::error(401, "authentication_error", "rejected"));
    }
    let options = builder(&cwd, &api)
        .key_helper(numbered(r#"echo "key-$n""#))
        .build()
        .unwrap();
    let messages = collect(options).await;
    assert_eq!(api.requests().len(), 3);
    assert_eq!(runs(&cwd), 3);
    let result = result(&messages);
    assert_eq!(result["terminal_reason"], "api_error", "{result}");
    assert_eq!(result["api_error_status"], 401, "{result}");
}

#[tokio::test]
async fn key_helper_a_401_with_an_api_key_option_is_not_refreshed_ts_02019() {
    let cwd = temp("ts02019");
    let api = MockApi::start().await.unwrap();
    api.push(Response::error(401, "authentication_error", "rejected"));
    api.push(Response::sse(fixtures::TEXT));
    let messages = collect(builder(&cwd, &api).api_key("sk-test-0001").build().unwrap()).await;
    assert_eq!(api.requests().len(), 1);
    let result = result(&messages);
    assert_eq!(result["terminal_reason"], "api_error", "{result}");
    assert_eq!(result["api_error_status"], 401, "{result}");
}

/// C001-TS-02020 as revised on 2026-12-02 (defect D-009; Q-keyhelpertext-01): the slow warning
/// names the helper by its credential source, never by its command. Each row runs in a child
/// process, so the credential comes only from the row's source.
#[test]
fn key_helper_slow_helper_warning_ts_02020() {
    let rows = [
        (
            json!({"key_helper": "sleep 11; echo key-slow-9d1e"}),
            11,
            Some("key helper option:key_helper took longer than 10 s"),
        ),
        (
            json!({"key_helper": "sleep 9; echo key-slow-9d1e"}),
            9,
            None,
        ),
        (
            json!({"user": {"apiKeyHelper": "sleep 11; echo key-slow-9d1e"}, "sources": ["user"]}),
            11,
            Some("key helper settings:apiKeyHelper took longer than 10 s"),
        ),
    ];
    let running: Vec<_> = rows
        .into_iter()
        .map(|(spec, seconds, text)| {
            std::thread::spawn(move || (row(spec.clone()), spec, seconds, text))
        })
        .collect();
    for handle in running {
        let (outcome, spec, seconds, text) = handle.join().unwrap();
        let records = outcome["diagnostics"].as_array().expect("diagnostics");
        let slow: Vec<&Value> = records
            .iter()
            .filter(|d| d["code"] == "auth.key_helper_slow")
            .collect();
        match text {
            Some(text) => {
                assert_eq!(slow.len(), 1, "{spec}: {records:?}");
                assert_eq!(slow[0]["message"], text, "{spec}");
            }
            None => assert!(
                !records
                    .iter()
                    .any(|d| d["message"].as_str().unwrap_or("").contains("key helper")),
                "{spec}: no record names a key helper: {records:?}"
            ),
        }
        let all = Value::Array(records.clone()).to_string();
        assert!(!all.contains("key-slow-9d1e"), "{spec}: {all}");
        assert!(!all.contains(&format!("sleep {seconds}")), "{spec}: {all}");
    }
}

#[tokio::test]
async fn key_helper_fails_on_3_attempts_ts_02021_ts_01054() {
    for failure in ["exit 1", "exit 0"] {
        let cwd = temp("ts02021");
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(fixtures::TEXT));
        let options = builder(&cwd, &api)
            .key_helper(counted(&format!("echo helper-secret-4b7c >&2; {failure}")))
            .build()
            .unwrap();
        let messages = collect(options).await;
        assert_eq!(runs(&cwd), 3, "{failure}");
        assert!(api.requests().is_empty(), "{failure}: no request");
        let result = result(&messages);
        assert_eq!(result["subtype"], "error_during_execution", "{result}");
        // C001-TS-01054, key-helper row.
        assert_eq!(result["terminal_reason"], "turn_setup_failed", "{result}");
        assert!(
            result["errors"][0].as_str().unwrap().contains("key helper"),
            "{result}"
        );
        assert!(
            !format!("{messages:?}").contains("helper-secret-4b7c"),
            "{failure}: the stream holds the helper's output"
        );
    }
}

#[tokio::test]
async fn key_helper_two_failures_then_a_success_ts_02022() {
    let cwd = temp("ts02022");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(fixtures::TEXT));
    let options = builder(&cwd, &api)
        .key_helper(numbered(
            r#"if [ "$n" -lt 3 ]; then exit 1; fi; echo "key-$n""#,
        ))
        .build()
        .unwrap();
    let messages = collect(options).await;
    assert_eq!(key_of(&api, 0).as_deref(), Some("key-3"));
    assert_eq!(result(&messages)["subtype"], "success");
}

// ---- Rows that read process environment variables: a child test process --------------------

const ROW: &str = "OXIGENT_KEY_HELPER_ROW";

/// A row: the child's spec, its process environment, an outcome field and its value.
type Case = (
    Value,
    Vec<(&'static str, &'static str)>,
    &'static str,
    &'static str,
);

/// A row with the init message's credential source too.
type CaseWithSource = (
    Value,
    Vec<(&'static str, &'static str)>,
    &'static str,
    &'static str,
    &'static str,
);

/// One credential row: the options and files of the child's query.
fn row(spec: Value) -> Value {
    row_with_env(spec, &[])
}

/// Runs `spec` in a child process whose environment holds `env` and none of the host's
/// credential variables; returns what the child observed.
fn row_with_env(spec: Value, env: &[(&str, &str)]) -> Value {
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child
        .args([
            "--exact",
            "key_helper_child_row",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(ROW, spec.to_string())
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("CLAUDE_CODE_OAUTH_TOKEN");
    for (k, v) in env {
        child.env(k, v);
    }
    let out = child.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout
        .lines()
        .find_map(|l| l.split_once("ROW-OUTCOME ").map(|(_, rest)| rest))
        .unwrap_or_else(|| {
            panic!(
                "no outcome: {stdout}\n{}",
                String::from_utf8_lossy(&out.stderr)
            )
        });
    serde_json::from_str(line).unwrap()
}

/// The child half: builds the row's query, runs it against its own mock server and prints the
/// outcome. Runs only when the parent sets the variable.
#[tokio::test]
async fn key_helper_child_row() {
    let Ok(spec) = std::env::var(ROW) else {
        return;
    };
    let spec: Value = serde_json::from_str(&spec).unwrap();
    let cwd = temp("row");
    let store = cwd.join(".store");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(fixtures::TEXT));
    let mut b = builder(&cwd, &api);
    if let Some(v) = spec["bearer"].as_str() {
        b = b.bearer_token(v);
    }
    if let Some(v) = spec["api_key"].as_str() {
        b = b.api_key(v);
    }
    if let Some(v) = spec["key_helper"].as_str() {
        b = b.key_helper(v);
    }
    for (k, v) in spec["env_option"].as_object().into_iter().flatten() {
        b = b.env(k, v.as_str().unwrap());
    }
    if let Some(user) = spec.get("user").filter(|u| !u.is_null()) {
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(store.join("settings.json"), user.to_string()).unwrap();
    }
    if let Some(project) = spec.get("project").filter(|p| !p.is_null()) {
        std::fs::create_dir_all(cwd.join(".claude")).unwrap();
        std::fs::write(
            cwd.join(".claude").join("settings.json"),
            project.to_string(),
        )
        .unwrap();
    }
    if spec["trusted"].as_bool() == Some(true) {
        remember(&store, &canonical_path(&cwd).unwrap()).unwrap();
    }
    let sources: Vec<SettingSource> = spec["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| match s.as_str().unwrap() {
            "user" => SettingSource::User,
            "project" => SettingSource::Project,
            _ => SettingSource::Local,
        })
        .collect();
    b = b.setting_sources(sources);
    let seen: Arc<Mutex<Vec<Diagnostic>>> = Arc::default();
    let sink = Arc::clone(&seen);
    b = b.diagnostics(move |d: &Diagnostic| sink.lock().unwrap().push(d.clone()));
    let mut outcome = json!({});
    match b.build() {
        Err(e) => outcome["error"] = json!(e.code()),
        Ok(options) => {
            let mut stream = query("Hi", options);
            let mut seen = Vec::new();
            while let Some(item) = stream.next().await {
                match item {
                    Err(e) => {
                        outcome["error"] = json!(e.code());
                        if seen.is_empty() {
                            outcome["first_item_error"] = json!(true);
                        }
                        break;
                    }
                    Ok(m) => seen.push(m),
                }
            }
            if let Some(Message::System(SystemMessage::Init(init))) = seen.first() {
                let init_json = serde_json::to_value(init).unwrap();
                outcome["init_source"] = init_json["credential_source"].clone();
                outcome["init_text"] = json!(init_json.to_string());
            }
        }
    }
    let requests = api.requests();
    outcome["requests"] = json!(requests.len());
    if let Some(r) = requests.first() {
        outcome["x_api_key"] = json!(r.header("x-api-key"));
        outcome["authorization"] = json!(r.header("authorization"));
    }
    outcome["helper_runs"] = json!(runs(&cwd));
    outcome["diagnostics"] = seen
        .lock()
        .unwrap()
        .iter()
        .map(|d| json!({"code": d.code, "message": d.message}))
        .collect();
    println!("ROW-OUTCOME {outcome}");
}

#[test]
fn key_helper_precedence_with_helpers_ts_02004() {
    // Row 1 has no helper and runs in credential.rs (C001-T-017); the rows with a helper:
    let h1 = counted("echo h1");
    let s1 = json!({"apiKeyHelper": counted("echo s1")});
    let cases: Vec<Case> = vec![
        (
            json!({"api_key": "k1", "key_helper": h1}),
            vec![("ANTHROPIC_AUTH_TOKEN", "t1")],
            "x_api_key",
            "k1",
        ),
        (
            json!({"key_helper": h1}),
            vec![("ANTHROPIC_AUTH_TOKEN", "t1"), ("ANTHROPIC_API_KEY", "e1")],
            "x_api_key",
            "h1",
        ),
        (
            json!({"user": s1, "sources": ["user"]}),
            vec![("ANTHROPIC_AUTH_TOKEN", "t1"), ("ANTHROPIC_API_KEY", "e1")],
            "authorization",
            "Bearer t1",
        ),
        (
            json!({"user": s1, "sources": ["user"]}),
            vec![("ANTHROPIC_API_KEY", "e1")],
            "x_api_key",
            "e1",
        ),
        (
            json!({"user": s1, "sources": ["user"]}),
            vec![],
            "x_api_key",
            "s1",
        ),
    ];
    for (spec, env, header, value) in cases {
        let outcome = row_with_env(spec.clone(), &env);
        assert_eq!(outcome[header], value, "{spec} {env:?}: {outcome}");
        let helper_ran = value == "h1" || value == "s1";
        assert_eq!(outcome["helper_runs"] != 0, helper_ran, "{spec}: {outcome}");
    }
}

#[test]
fn key_helper_an_untrusted_project_helper_is_not_used_ts_02005() {
    let outcome = row(json!({
        "project": {"apiKeyHelper": counted("echo p1")},
        "sources": ["project"],
    }));
    assert_eq!(outcome["error"], "ERR-AUTH-001", "{outcome}");
    assert_eq!(outcome["helper_runs"], 0, "{outcome}");
    assert_eq!(outcome["requests"], 0, "{outcome}");
}

#[test]
fn key_helper_settings_are_not_read_unless_listed_ts_02006() {
    let outcome = row(json!({"user": {"apiKeyHelper": counted("echo s1")}}));
    assert_eq!(outcome["error"], "ERR-AUTH-001", "{outcome}");
    assert_eq!(outcome["helper_runs"], 0, "{outcome}");
}

#[test]
fn key_helper_init_names_the_source_ts_02011() {
    let cases: Vec<Case> = vec![
        (
            json!({"bearer": "cred-b-77"}),
            vec![],
            "option:bearer_token",
            "cred-b-77",
        ),
        (
            json!({"api_key": "cred-k-77"}),
            vec![],
            "option:api_key",
            "cred-k-77",
        ),
        (
            json!({"key_helper": "echo cred-h-77"}),
            vec![],
            "option:key_helper",
            "cred-h-77",
        ),
        (
            json!({}),
            vec![("ANTHROPIC_AUTH_TOKEN", "cred-t-77")],
            "env:ANTHROPIC_AUTH_TOKEN",
            "cred-t-77",
        ),
        (
            json!({}),
            vec![("ANTHROPIC_API_KEY", "cred-e-77")],
            "env:ANTHROPIC_API_KEY",
            "cred-e-77",
        ),
        (
            json!({"user": {"apiKeyHelper": "echo cred-s-77"}, "sources": ["user"]}),
            vec![],
            "settings:apiKeyHelper",
            "cred-s-77",
        ),
    ];
    for (spec, env, source, value) in cases {
        let outcome = row_with_env(spec.clone(), &env);
        assert_eq!(outcome["init_source"], source, "{spec}: {outcome}");
        assert!(
            !outcome["init_text"].as_str().unwrap().contains(value),
            "{spec}: {outcome}"
        );
    }
}

#[test]
fn key_helper_empty_sources_are_skipped_ts_02068() {
    let s1 = json!({"apiKeyHelper": "echo s1"});
    let cases: Vec<CaseWithSource> = vec![
        (
            json!({"bearer": "", "api_key": "k1"}),
            vec![],
            "x_api_key",
            "k1",
            "option:api_key",
        ),
        (
            json!({"api_key": ""}),
            vec![("ANTHROPIC_AUTH_TOKEN", "t1")],
            "authorization",
            "Bearer t1",
            "env:ANTHROPIC_AUTH_TOKEN",
        ),
        (
            json!({}),
            vec![("ANTHROPIC_AUTH_TOKEN", ""), ("ANTHROPIC_API_KEY", "e1")],
            "x_api_key",
            "e1",
            "env:ANTHROPIC_API_KEY",
        ),
        (
            json!({"user": s1, "sources": ["user"]}),
            vec![("ANTHROPIC_API_KEY", "")],
            "x_api_key",
            "s1",
            "settings:apiKeyHelper",
        ),
    ];
    for (spec, env, header, value, source) in cases {
        let outcome = row_with_env(spec.clone(), &env);
        assert_eq!(outcome[header], value, "{spec}: {outcome}");
        assert_eq!(outcome["init_source"], source, "{spec}: {outcome}");
    }
}

#[test]
fn key_helper_every_source_empty_is_no_credential_ts_02069() {
    let outcome = row_with_env(
        json!({"bearer": "", "api_key": "", "key_helper": "",
            "user": {"apiKeyHelper": ""}, "sources": ["user"]}),
        &[("ANTHROPIC_AUTH_TOKEN", ""), ("ANTHROPIC_API_KEY", "")],
    );
    assert_eq!(outcome["error"], "ERR-AUTH-001", "{outcome}");
    assert_eq!(outcome["first_item_error"], true, "{outcome}");
    assert_eq!(outcome["helper_runs"], 0, "{outcome}");
    assert_eq!(outcome["requests"], 0, "{outcome}");
}

#[test]
fn key_helper_receives_the_effective_env_entries_ts_02084() {
    let helper = r#"printf '%s' "$HELPER_SECRET""#;
    let process = [("HELPER_SECRET", "from-process")];
    let outcome = row_with_env(
        json!({"key_helper": helper, "env_option": {"HELPER_SECRET": "from-option"}}),
        &process,
    );
    assert_eq!(outcome["x_api_key"], "from-option", "{outcome}");
    let outcome = row_with_env(
        json!({"key_helper": helper, "user": {"env": {"HELPER_SECRET": "from-setting"}},
            "sources": ["user"]}),
        &process,
    );
    assert_eq!(outcome["x_api_key"], "from-setting", "{outcome}");
}

#[test]
fn key_helper_a_trusted_shared_file_helper_is_used_ts_0832() {
    // C001-TS-0832, the apiKeyHelper row: the trusted shared file's helper gives the key.
    let outcome = row(json!({
        "project": {"apiKeyHelper": "echo sk-ant-helper-0003"},
        "sources": ["project"],
        "trusted": true,
    }));
    assert_eq!(outcome["x_api_key"], "sk-ant-helper-0003", "{outcome}");
}
