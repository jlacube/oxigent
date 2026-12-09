//! C001-TC-073 (C001-T-072): the system prompt of the model requests through `query()` and
//! `Client` against the mock Messages API server, C001-TS-1101 to C001-TS-1111 and C001-TS-1132
//! (C001-REQ-1101 to C001-REQ-1106). C001-TS-1110 runs its host's row here; every row, with crafted
//! hosts, runs at assembly level in `crates/oxigent-core/tests/system_prompt.rs`. The
//! `nogitbash_` scenario runs where Git for Windows is not installed (the
//! `test-windows-no-gitbash` job); elsewhere it prints a skip.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};

use futures_util::StreamExt;
use oxigent::{Client, Message, OptionsBuilder, SystemPrompt, query};
use oxigent_core::prompt::system;
use oxigent_it::mock_api::{MockApi, Response};
use serde_json::Value;
use support::{echo_call, scrubbed, temp_dir, text_response, with_echo};

fn builder(api: &MockApi, name: &str) -> OptionsBuilder {
    scrubbed(name)
        .api_key("sk-test-0001")
        .base_url(api.base_url())
}

fn preset(append: Option<&str>) -> SystemPrompt {
    SystemPrompt::Preset {
        append: append.map(str::to_owned),
    }
}

/// The system prompt of a request body.
fn system_of(body: &Value) -> String {
    match &body["system"] {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join(""),
        other => panic!("no system prompt: {other}"),
    }
}

/// Runs a one-turn query; returns the system prompt of its first request.
async fn first_system(
    name: &str,
    options: impl FnOnce(OptionsBuilder) -> OptionsBuilder,
) -> String {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "ok")));
    let mut stream = query(
        "List the files".to_owned(),
        options(builder(&api, name)).build().unwrap(),
    );
    while let Some(item) = stream.next().await {
        item.unwrap();
    }
    system_of(&api.requests()[0].body)
}

/// The environment block that ends a preset prompt.
fn block_of(prompt: &str) -> &str {
    let (_, block) = prompt.rsplit_once("\n\n").unwrap();
    assert!(
        block.starts_with("<environment>") && block.ends_with("</environment>"),
        "{block}"
    );
    block
}

#[tokio::test]
async fn ts_1101_custom_string_replaces_the_whole_prompt() {
    let cwd = temp_dir("sp1101");
    let system = first_system("sp1101", |b| {
        b.cwd(&cwd)
            .system_prompt(SystemPrompt::Custom("You are a SQL reviewer.".to_owned()))
    })
    .await;
    assert_eq!(system, "You are a SQL reviewer.");
    assert!(!system.contains(&cwd.display().to_string()));
}

#[tokio::test]
async fn ts_1102_whitespace_and_non_ascii_are_kept_byte_for_byte() {
    let text = "  Réponds en français.\n\n";
    let system = first_system("sp1102", |b| {
        b.system_prompt(SystemPrompt::Custom(text.to_owned()))
    })
    .await;
    assert_eq!(system.as_bytes(), text.as_bytes());
}

#[tokio::test]
async fn ts_1103_preset_prompt_is_sent() {
    let cwd = temp_dir("sp1103");
    let system = first_system("sp1103", |b| b.cwd(&cwd).system_prompt(preset(None))).await;
    assert!(system.starts_with(system::preset_text()));
    let block = block_of(&system);
    assert!(block.contains(&format!("Working directory: {}\n", cwd.display())));
}

#[tokio::test]
async fn ts_1104_preset_with_appended_text() {
    let system = first_system("sp1104", |b| {
        b.system_prompt(preset(Some("Always answer in French.")))
    })
    .await;
    let rest = system.strip_prefix(system::preset_text()).unwrap();
    let rest = rest
        .strip_prefix("\n\nAlways answer in French.\n\n")
        .unwrap();
    assert_eq!(rest, block_of(&system));
}

#[tokio::test]
async fn ts_1105_multi_line_appended_text_is_kept_verbatim() {
    let line = "y".repeat(993);
    let append = format!("First rule.\n{line}\n {line}");
    assert_eq!((append.lines().count(), append.len()), (3, 2_000));
    let system = first_system("sp1105", |b| b.system_prompt(preset(Some(&append)))).await;
    let expected_prefix = format!("{}\n\n{append}\n\n", system::preset_text());
    assert!(system.starts_with(&expected_prefix));
    assert_eq!(&system[expected_prefix.len()..], block_of(&system));
}

#[tokio::test]
async fn ts_1106_base_prompt_by_default() {
    let system = first_system("sp1106", |b| b).await;
    assert_eq!(system, system::base_text());
    assert!(!system.contains(system::preset_text()));
}

#[tokio::test]
async fn ts_1107_every_request_of_a_session_carries_the_same_prompt() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&echo_call("msg_1", "toolu_1", "a")));
    api.push(Response::sse(&echo_call("msg_2", "toolu_2", "b")));
    api.push(Response::sse(&text_response("msg_3", "done")));
    api.push(Response::sse(&text_response("msg_4", "again")));
    let options = with_echo(builder(&api, "sp1107"))
        .system_prompt(preset(None))
        .build()
        .unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    for prompt in ["first", "second"] {
        client.send(prompt).await.unwrap();
        while let Some(item) = stream.next().await {
            if matches!(item.unwrap(), Message::Result(_)) {
                break;
            }
        }
    }
    client.close().await.unwrap();
    let requests = api.requests();
    assert_eq!(requests.len(), 4);
    let first = system_of(&requests[0].body);
    for request in &requests[1..] {
        assert_eq!(system_of(&request.body).as_bytes(), first.as_bytes());
    }
}

/// A persisted session started with `prompt`; returns its storage, cwd, ID and transcript.
async fn persisted(
    api: &MockApi,
    name: &str,
    prompt: SystemPrompt,
) -> (PathBuf, PathBuf, String, PathBuf) {
    let root = temp_dir(name);
    let (cwd, storage) = (root.join("proj"), root.join("store"));
    std::fs::create_dir_all(&cwd).unwrap();
    api.push(Response::sse(&text_response("msg_s", "started")));
    let mut stream = query(
        "start".to_owned(),
        builder(api, name)
            .cwd(&cwd)
            .storage_dir(&storage)
            .persist_session(true)
            .system_prompt(prompt)
            .build()
            .unwrap(),
    );
    let mut id = String::new();
    while let Some(item) = stream.next().await {
        if let Message::Result(r) = item.unwrap() {
            id = r.session_id.to_string();
        }
    }
    let file = transcript(&storage, &id);
    (storage, cwd, id, file)
}

fn transcript(storage: &Path, id: &str) -> PathBuf {
    for project in std::fs::read_dir(storage.join("projects"))
        .unwrap()
        .flatten()
    {
        let file = project.path().join("sessions").join(format!("{id}.jsonl"));
        if file.exists() {
            return file;
        }
    }
    panic!("no transcript of {id}");
}

fn prompt_records(file: &Path) -> Vec<Value> {
    std::fs::read_to_string(file)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|r| r["kind"] == "system_prompt")
        .collect()
}

/// Resumes `id` with `prompt`; returns the system prompt of the next request.
async fn resume_system(
    api: &MockApi,
    storage: &Path,
    cwd: &Path,
    id: &str,
    prompt: SystemPrompt,
) -> String {
    let before = api.requests().len();
    api.push(Response::sse(&text_response("msg_r", "resumed")));
    let mut stream = query(
        "Continue".to_owned(),
        builder(api, "resume")
            .cwd(cwd)
            .storage_dir(storage)
            .persist_session(true)
            .resume(id)
            .system_prompt(prompt)
            .build()
            .unwrap(),
    );
    while let Some(item) = stream.next().await {
        item.unwrap();
    }
    system_of(&api.requests()[before].body)
}

#[tokio::test]
async fn ts_1108_a_resumed_session_reuses_its_recorded_prompt() {
    let api = MockApi::start().await.unwrap();
    let (storage, cwd, id, file) = persisted(&api, "sp1108", preset(None)).await;
    // The recorded text is replaced, its configuration digest kept.
    let text = std::fs::read_to_string(&file).unwrap();
    let recorded = prompt_records(&file)[0]["text"]
        .as_str()
        .unwrap()
        .to_owned();
    let encoded = serde_json::to_string(&recorded).unwrap();
    assert!(text.contains(&encoded));
    std::fs::write(&file, text.replace(&encoded, "\"RECORDED-PROMPT-R1\"")).unwrap();
    let system = resume_system(&api, &storage, &cwd, &id, preset(None)).await;
    assert_eq!(system, "RECORDED-PROMPT-R1");
    assert_eq!(prompt_records(&file).len(), 1, "no new record");
}

#[tokio::test]
async fn ts_1109_a_changed_configuration_on_resume_builds_a_new_prompt() {
    let api = MockApi::start().await.unwrap();
    let (storage, cwd, id, file) = persisted(&api, "sp1109", preset(Some("Rule A"))).await;
    let system = resume_system(&api, &storage, &cwd, &id, preset(Some("Rule B"))).await;
    assert!(
        system.contains("Rule B") && !system.contains("Rule A"),
        "{system}"
    );
    // The new prompt is recorded with its own digest.
    let records = prompt_records(&file);
    assert_eq!(records.len(), 2);
    assert_ne!(records[0]["config_digest"], records[1]["config_digest"]);
    assert_eq!(records[1]["text"], system.as_str());
}

/// The shell the Bash tool uses on this host, as the environment block states it.
fn host_shell() -> Option<PathBuf> {
    oxigent_core::process::shell::locate(
        None,
        &oxigent_core::process::shell::HostEnv::from_process(),
    )
    .ok()
    .map(|s| s.path)
}

#[tokio::test]
async fn ts_1110_environment_block_of_this_host() {
    let cwd = temp_dir("sp1110");
    let system = first_system("sp1110", |b| b.cwd(&cwd).system_prompt(preset(None))).await;
    let block = block_of(&system);
    let os = oxigent_core::prompt::environment::os_version().await;
    assert_ne!(os, "unknown");
    for fact in [
        format!("Working directory: {}\n", cwd.display()),
        format!("Platform: {}\n", std::env::consts::OS),
        format!("OS version: {os}\n"),
    ] {
        assert!(block.contains(&fact), "{fact:?} in {block}");
    }
    if let Some(shell) = host_shell() {
        assert!(
            block.contains(&format!("Shell: {}\n", shell.display())),
            "{block}"
        );
    }
}

#[tokio::test]
async fn ts_1111_a_directory_with_spaces_and_non_ascii_is_stated_verbatim() {
    let cwd = temp_dir("sp1111").join("my project").join("Zoë");
    std::fs::create_dir_all(&cwd).unwrap();
    let system = first_system("sp1111", |b| b.cwd(&cwd).system_prompt(preset(None))).await;
    assert!(
        block_of(&system).contains(&format!("Working directory: {}\n", cwd.display())),
        "{system}"
    );
}

#[cfg(windows)]
#[tokio::test]
async fn nogitbash_ts_1132_without_a_shell_the_block_says_none_is_available() {
    if host_shell().is_some() {
        eprintln!("Git Bash is installed on this runner: scenario runs in test-windows-no-gitbash");
        return;
    }
    let system = first_system("sp1132", |b| b.system_prompt(preset(None))).await;
    let block = block_of(&system);
    assert!(
        block.contains(&format!(
            "Shell: {}\n",
            oxigent_core::prompt::environment::NO_SHELL
        )),
        "{block}"
    );
    assert!(!block.to_lowercase().contains("bash.exe"), "{block}");
}
