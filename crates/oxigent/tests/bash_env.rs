//! C001-T-053: the environment of Bash commands (C001-REQ-0514 to C001-REQ-0517, C001-REQ-0526;
//! C001-IF-001 §11) through `query()` with the Bash tool selected and the mock Messages API
//! server, and the env settings scenarios C001-TS-0818 and C001-TS-0820.
//!
//! The scenarios that name process environment variables run in a child test process whose
//! environment the parent sets (the parent removes the host's credential variables first).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use futures_util::StreamExt;
use oxigent::{Options, SettingSource, query};
use oxigent_it::mock_api::{MockApi, Response, bash_call, fixtures};
use serde_json::{Value, json};

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-bashenv-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

/// The text of the tool result in request `n` (the last message of its body).
fn tool_result(api: &MockApi, n: usize) -> String {
    let body = &api.requests()[n].body;
    let last = body["messages"].as_array().unwrap().last().unwrap();
    last["content"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| b["type"] == "tool_result")
        .flat_map(|b| b["content"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| c["text"].as_str().map(str::to_owned))
        .collect()
}

// ---- The child: runs a spec of options and commands, prints what it observed ---------------

const SPEC: &str = "OXIGENT_BASH_ENV_SPEC";

fn builder(spec: &Value, cwd: &Path, api: &MockApi) -> oxigent::OptionsBuilder {
    let store = cwd.join(".store");
    let mut b = Options::builder()
        .cwd(cwd)
        .storage_dir(&store)
        .persist_session(false)
        .base_url(api.base_url())
        .tools(["Bash"])
        .allowed_tools([spec["allow"].as_str().unwrap_or("Bash").to_owned()]);
    if let Some(key) = spec["api_key"].as_str() {
        b = b.api_key(key);
    }
    for (k, v) in spec["env"].as_object().into_iter().flatten() {
        b = b.env(k, v.as_str().unwrap());
    }
    for name in spec["unset"].as_array().into_iter().flatten() {
        b = b.env_unset(name.as_str().unwrap());
    }
    if spec["empty_base"] == true {
        b = b.empty_base_env(true);
    }
    if let Some(p) = spec.get("programmatic").filter(|p| !p.is_null()) {
        b = b.settings_json(p.to_string());
    }
    let mut sources = Vec::new();
    if let Some(user) = spec.get("user").filter(|u| !u.is_null()) {
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(store.join("settings.json"), user.to_string()).unwrap();
        sources.push(SettingSource::User);
    }
    if let Some(project) = spec.get("project").filter(|p| !p.is_null()) {
        std::fs::create_dir_all(cwd.join(".claude")).unwrap();
        std::fs::write(cwd.join(".claude/settings.json"), project.to_string()).unwrap();
        sources.push(SettingSource::Project);
    }
    b.setting_sources(sources)
}

/// Runs `commands` as consecutive Bash calls of one query; returns the tool results and the
/// x-api-key of every request.
async fn run(spec: &Value) -> (Vec<String>, Vec<Option<String>>) {
    let cwd = temp("run");
    let api = MockApi::start().await.unwrap();
    let commands: Vec<&str> = spec["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    for command in &commands {
        api.push(Response::sse(&bash_call(command, None)));
    }
    api.push(Response::sse(fixtures::TEXT));
    let options = builder(spec, &cwd, &api).build().unwrap();
    let items: Vec<_> = query("Run", options).collect().await;
    assert!(items.iter().all(Result::is_ok), "{items:?}");
    let results = (1..=commands.len()).map(|n| tool_result(&api, n)).collect();
    let keys = api
        .requests()
        .iter()
        .map(|r| r.header("x-api-key").map(str::to_owned))
        .collect();
    (results, keys)
}

#[tokio::test]
async fn bash_env_child() {
    let Ok(spec) = std::env::var(SPEC) else {
        return;
    };
    let spec: Value = serde_json::from_str(&spec).unwrap();
    let outcome = if spec["concurrent"] == true {
        // C001-TS-0820: two queries at once with different programmatic env values.
        let a = json!({"api_key": "k", "programmatic": {"env": {"FOO": "a"}}, "commands": ["printenv FOO"]});
        let b = json!({"api_key": "k", "programmatic": {"env": {"FOO": "b"}}, "commands": ["printenv FOO"]});
        let ((ra, _), (rb, _)) = tokio::join!(run(&a), run(&b));
        json!({"a": ra[0], "b": rb[0], "host_foo": std::env::var("FOO").ok()})
    } else {
        let (results, keys) = run(&spec).await;
        json!({"results": results, "keys": keys})
    };
    println!("BASH-ENV-OUTCOME {outcome}");
}

fn child(spec: &Value, env: &[(&str, &str)]) -> Value {
    let mut c = std::process::Command::new(std::env::current_exe().unwrap());
    c.args([
        "--exact",
        "bash_env_child",
        "--nocapture",
        "--test-threads=1",
    ])
    .env(SPEC, spec.to_string())
    .env_remove("ANTHROPIC_API_KEY")
    .env_remove("ANTHROPIC_AUTH_TOKEN")
    .env_remove("ANTHROPIC_BASE_URL");
    for name in [
        "KEEP",
        "FOO",
        "INHERITED",
        "MODE",
        "REMOVE_ME",
        "INJECTED",
        "TOOLCHAIN",
        "ONLY",
    ] {
        c.env_remove(name);
    }
    // An empty HOME: the host's start-up files do not run in the commands (C001-REQ-0508).
    let home = temp("child-home");
    c.env("HOME", &home);
    for (k, v) in env {
        c.env(k, v);
    }
    let out = c.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout
        .lines()
        .find_map(|l| l.split_once("BASH-ENV-OUTCOME ").map(|(_, r)| r))
        .unwrap_or_else(|| panic!("{stdout}\n{}", String::from_utf8_lossy(&out.stderr)));
    serde_json::from_str(line).unwrap()
}

fn first(outcome: &Value) -> String {
    outcome["results"][0]
        .as_str()
        .unwrap()
        .trim_end()
        .to_owned()
}

#[test]
fn bash_env_export_and_unset_do_not_persist_ts_0525() {
    for change in ["export FOO=bar", "unset KEEP"] {
        let outcome = child(
            &json!({"api_key": "k", "commands": [change, r#"echo "[${FOO-unset}] [${KEEP-unset}]""#]}),
            &[("KEEP", "1")],
        );
        assert_eq!(
            outcome["results"][1].as_str().unwrap().trim_end(),
            "[unset] [1]",
            "{change}"
        );
    }
}

#[test]
fn bash_env_overlay_an_env_option_entry_ts_0526() {
    let outcome = child(
        &json!({"api_key": "k", "env": {"TOOLCHAIN": "/opt/tc"}, "commands": [r#"echo "$INHERITED $TOOLCHAIN""#]}),
        &[("INHERITED", "from-parent")],
    );
    assert_eq!(first(&outcome), "from-parent /opt/tc");
}

/// A row of C001-TS-0527: process, settings and option values of MODE, and the value seen.
type Precedence = (
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    &'static str,
);

#[test]
fn bash_env_precedence_of_the_env_sources_ts_0527() {
    let echo = r#"echo "[${MODE-unset}]""#;
    let rows: [Precedence; 3] = [
        (Some("proc"), None, Some("opt"), "opt"),
        (Some("proc"), Some("settings"), None, "settings"),
        (None, Some("settings"), Some("opt"), "opt"),
    ];
    for (process, settings, option, seen) in rows {
        let mut spec = json!({"api_key": "k", "commands": [echo]});
        if let Some(s) = settings {
            spec["user"] = json!({"env": {"MODE": s}});
        }
        if let Some(o) = option {
            spec["env"] = json!({"MODE": o});
        }
        let env: Vec<(&str, &str)> = process.map(|p| ("MODE", p)).into_iter().collect();
        assert_eq!(
            first(&child(&spec, &env)),
            format!("[{seen}]"),
            "{process:?} {settings:?} {option:?}"
        );
    }
}

#[test]
fn bash_env_an_untrusted_project_env_does_not_apply_ts_0528() {
    let outcome = child(
        &json!({"api_key": "k", "project": {"env": {"INJECTED": "x"}}, "commands": [r#"echo "[${INJECTED-unset}]""#]}),
        &[],
    );
    assert_eq!(first(&outcome), "[unset]");
}

#[test]
fn bash_env_an_env_entry_does_not_change_the_credential_ts_0529() {
    let outcome = child(
        &json!({"api_key": "key-K", "env": {"ANTHROPIC_API_KEY": "key-other"}, "commands": ["echo $ANTHROPIC_API_KEY"]}),
        &[],
    );
    assert_eq!(first(&outcome), "key-other");
    for key in outcome["keys"].as_array().unwrap() {
        assert_eq!(key, "key-K");
    }
}

#[test]
fn bash_env_remove_a_variable_ts_0531() {
    let echo = r#"echo "[${REMOVE_ME-unset}]""#;
    let from_process = child(
        &json!({"api_key": "k", "unset": ["REMOVE_ME"], "commands": [echo]}),
        &[("REMOVE_ME", "1")],
    );
    assert_eq!(first(&from_process), "[unset]");
    let from_settings = child(
        &json!({"api_key": "k", "unset": ["REMOVE_ME"], "user": {"env": {"REMOVE_ME": "s"}}, "commands": [echo]}),
        &[],
    );
    assert_eq!(first(&from_settings), "[unset]");
}

#[test]
fn bash_env_empty_base_environment_ts_0532_ts_0533() {
    let path = if cfg!(windows) {
        format!("{}\\System32", std::env::var("SystemRoot").unwrap())
    } else {
        "/usr/bin:/bin".to_owned()
    };
    let two = child(
        &json!({"api_key": "k", "empty_base": true, "env": {"ONLY": "1", "PATH": path},
            "commands": [r#"echo "[${INHERITED-unset}] [$ONLY]""#]}),
        &[("INHERITED", "1")],
    );
    // The first line: with no HOME, a runner's start-up file may write to standard error (the
    // prelude sources it, C001-REQ-0508).
    assert_eq!(first(&two).lines().next().unwrap(), "[unset] [1]");
    let none = child(
        &json!({"api_key": "k", "empty_base": true, "commands": [r#"echo "[${INHERITED-unset}]""#]}),
        &[("INHERITED", "1")],
    );
    let none = first(&none);
    assert_eq!(none.lines().next().unwrap(), "[unset]");
    assert!(!none.contains("[exit code"), "exit code 0: {none}");
}

#[test]
fn bash_env_an_anthropic_api_key_entry_and_the_credential_ts_0556() {
    let echo = "echo $ANTHROPIC_API_KEY";
    let option = child(
        &json!({"env": {"ANTHROPIC_API_KEY": "key-opt"}, "commands": [echo]}),
        &[("ANTHROPIC_API_KEY", "key-proc")],
    );
    assert_eq!(first(&option), "key-opt");
    assert!(
        option["keys"]
            .as_array()
            .unwrap()
            .iter()
            .all(|k| k == "key-proc"),
        "{option}"
    );
    let setting = child(
        &json!({"user": {"env": {"ANTHROPIC_API_KEY": "key-set"}}, "commands": [echo]}),
        &[("ANTHROPIC_API_KEY", "key-proc")],
    );
    assert_eq!(first(&setting), "key-set");
    assert!(
        setting["keys"]
            .as_array()
            .unwrap()
            .iter()
            .all(|k| k == "key-set"),
        "{setting}"
    );
}

#[test]
fn bash_env_env_overrides_the_host_value_ts_0818() {
    let outcome = child(
        &json!({"api_key": "k", "allow": "Bash(printenv FOO)", "user": {"env": {"FOO": "from-settings"}}, "commands": ["printenv FOO"]}),
        &[("FOO", "host")],
    );
    assert_eq!(first(&outcome), "from-settings");
}

#[test]
fn bash_env_two_concurrent_queries_with_different_env_ts_0820() {
    let outcome = child(&json!({"concurrent": true}), &[]);
    assert_eq!(outcome["a"].as_str().unwrap().trim_end(), "a");
    assert_eq!(outcome["b"].as_str().unwrap().trim_end(), "b");
    assert!(outcome["host_foo"].is_null(), "{outcome}");
}

// ---- Options validation (C001-REQ-0526) ------------------------------------------------------

fn base() -> oxigent::OptionsBuilder {
    Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .api_key("k")
}

#[test]
fn bash_env_rejected_entries_ts_0553() {
    let rows: [(oxigent::OptionsBuilder, &str); 5] = [
        (base().env("", "x"), ""),
        (base().env("A=B", "x"), "A=B"),
        (base().env("A\0B", "x"), "A\0B"),
        (base().env_unset("A=B"), "A=B"),
        (base().env_unset(""), ""),
    ];
    for (builder, named) in rows {
        let error = builder.build().expect_err("rejected");
        assert_eq!(error.code(), "ERR-CFG-020", "{named:?}");
        assert!(
            format!("{error:?}").contains(&format!("{named:?}"))
                || error.to_string().contains(named),
            "{named:?}: {error}"
        );
    }
}

#[test]
fn bash_env_a_value_holding_nul_is_rejected_without_the_value_ts_0554() {
    let error = base()
        .env("DEPLOY_TOKEN", "canary-7f3a9c2e\0tail")
        .build()
        .expect_err("rejected");
    assert_eq!(error.code(), "ERR-CFG-020");
    assert!(error.to_string().contains("DEPLOY_TOKEN"));
    for text in [error.to_string(), format!("{error:?}")] {
        assert!(
            !text.contains("canary-7f3a9c2e") && !text.contains("tail"),
            "{text}"
        );
    }
}

#[test]
fn bash_env_accepted_entries_ts_0555() {
    for builder in [
        base().env("A_1", ""),
        base().env("OPTS", "a=b=c"),
        base().env("LANG", "Grüße"),
        base().env_unset("OLD_VAR"),
    ] {
        builder.build().expect("accepted");
    }
}

// ---- C001-T-067: env values stay out of diagnostics and transcripts (C001-TS-0530) -----------

/// A 32-character canary of letters and digits, different on every run.
fn canary() -> String {
    use std::hash::{BuildHasher, RandomState};
    let alphabet = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789";
    let state = RandomState::new();
    (0..32u64)
        .map(|i| alphabet[(state.hash_one(i) % alphabet.len() as u64) as usize] as char)
        .collect()
}

/// Every file under `dir` whose name ends with `.jsonl`.
fn jsonl_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(jsonl_files(&path));
        } else if path.extension().is_some_and(|e| e == "jsonl") {
            found.push(path);
        }
    }
    found
}

#[tokio::test]
async fn bash_env_values_stay_out_of_diagnostics_and_transcripts_ts_0530() {
    let token = canary();
    let cwd = temp("0530");
    let store = cwd.with_extension("store");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&bash_call("true", None)));
    api.push(Response::sse(fixtures::TEXT));
    let sink = oxigent_it::sink::RecordingSink::new();
    let options = Options::builder()
        .cwd(&cwd)
        .storage_dir(&store)
        .api_key("sk-ant-test")
        .base_url(api.base_url())
        .env("NO_PROXY", "*")
        .env("DEPLOY_TOKEN", &token)
        .tools(["Bash"])
        .allowed_tools(["Bash"])
        .persist_session(true)
        .diagnostics(sink.clone())
        .diagnostics_level(oxigent::DiagnosticLevel::Debug)
        .build()
        .unwrap();
    let debug = format!("{options:?}");
    let items: Vec<_> = query("Run", options).collect().await;
    assert!(items.iter().all(Result::is_ok), "{items:?}");
    assert_eq!(api.requests().len(), 2, "the Bash call ran");
    let diagnostics = format!("{:?}", sink.records());
    assert!(!diagnostics.is_empty());
    let transcripts = jsonl_files(&store);
    assert_eq!(transcripts.len(), 1, "one transcript");
    let transcript = std::fs::read_to_string(&transcripts[0]).unwrap();
    assert!(transcript.contains("\"kind\":\"turn_end\""));
    for start in 0..=token.len() - 8 {
        let piece = &token[start..start + 8];
        assert!(!diagnostics.contains(piece), "diagnostics hold {piece}");
        assert!(
            !debug.contains(piece),
            "the options' Debug output holds {piece}"
        );
        assert!(!transcript.contains(piece), "the transcript holds {piece}");
    }
    let _ = std::fs::remove_dir_all(&cwd);
    let _ = std::fs::remove_dir_all(&store);
}
