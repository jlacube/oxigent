//! C001-T-124 (extension of C001-TC-074): project-context scenarios of earlier tasks that need the
//! loader of C001-T-073, through `query()` against the mock Messages API server: C001-TS-02054
//! (from C001-T-014: the same prefix in every request), C001-TS-0758 (from C001-T-041: no
//! configuration from an added directory) and C001-TS-0808 (from C001-T-031: own files under the
//! storage directory). C001-TS-0758 and C001-TS-0808 need the facade's settings, callbacks and
//! Bash tool, so they run here rather than in `crates/oxigent-core/tests/project_context.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use futures_util::StreamExt;
use oxigent::{
    PermissionDecision, PermissionRule, PermissionUpdate, PermissionUpdateKind, RuleBehavior,
    SettingSource, TrustAnswer, UpdateDestination, query,
};
use oxigent_it::handlers::RecordingPermissionHandler;
use oxigent_it::mock_api::{MockApi, Response};
use serde_json::{Value, json};
use support::{echo_call, scrubbed, temp_dir, text_response, tool_call, with_echo};

const ALL: [SettingSource; 3] = [
    SettingSource::User,
    SettingSource::Project,
    SettingSource::Local,
];

async fn drain(options: oxigent::Options, prompt: &str) {
    let mut stream = query(prompt.to_owned(), options);
    while let Some(item) = stream.next().await {
        item.unwrap();
    }
}

fn holds(api: &MockApi, needle: &str) -> bool {
    api.requests()
        .iter()
        .any(|r| r.body.to_string().contains(needle))
}

#[tokio::test]
async fn ts_02054_three_requests_share_one_prefix() {
    let root = temp_dir("cp02054");
    let cwd = root.join("proj");
    std::fs::create_dir_all(&cwd).unwrap();
    std::fs::write(cwd.join("CLAUDE.md"), "Use tabs.\n").unwrap();
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&echo_call("msg_1", "toolu_1", "one")));
    api.push(Response::sse(&echo_call("msg_2", "toolu_2", "two")));
    api.push(Response::sse(&text_response("msg_3", "done")));
    let options = with_echo(scrubbed("cp02054"))
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .cwd(&cwd)
        .setting_sources([SettingSource::Project])
        .build()
        .unwrap();
    drain(options, "Use tools twice").await;
    let requests = api.requests();
    assert_eq!(requests.len(), 3);
    // The prefix: tool definitions, system prompt, then the project-context block that opens the
    // conversation; the cache marker of the latest message moves, the prefix does not.
    let prefix = |body: &Value| {
        let context = body["messages"][0]["content"][0].clone();
        assert!(
            context["text"].as_str().unwrap().contains("Use tabs."),
            "{context}"
        );
        (
            serde_json::to_vec(&body["tools"]).unwrap(),
            serde_json::to_vec(&body["system"]).unwrap(),
            serde_json::to_vec(&context).unwrap(),
        )
    };
    let first = prefix(&requests[0].body);
    for request in &requests[1..] {
        assert_eq!(prefix(&request.body), first);
    }
    // Tools and system prompt are fields of their own ahead of the conversation in the API's
    // prefix order (tools, system, messages); the context block is the first content of the
    // first message, before the prompt.
    for request in &requests {
        assert!(request.body["tools"].is_array() && request.body["system"].is_array());
        let first = &request.body["messages"][0]["content"];
        assert!(first[1]["text"] == "Use tools twice", "{first}");
    }
    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn ts_0758_configuration_in_an_added_directory_is_ignored() {
    let root = temp_dir("cp0758");
    let (cwd, lib) = (root.join("work"), root.join("lib"));
    std::fs::create_dir_all(&cwd).unwrap();
    std::fs::create_dir_all(lib.join(".claude")).unwrap();
    std::fs::write(
        lib.join(".claude").join("settings.json"),
        json!({"permissions": {"allow": ["Bash(make *)"]}}).to_string(),
    )
    .unwrap();
    std::fs::write(lib.join("CLAUDE.md"), "LIB-CANARY-7731\n").unwrap();
    std::fs::write(lib.join("x.txt"), "x\n").unwrap();
    let api = MockApi::start().await.unwrap();
    // A Read in the added directory too: it loads no project context from there.
    api.push(Response::sse(&tool_call(
        "msg_r",
        "toolu_r",
        "Read",
        &json!({"file_path": lib.join("x.txt").display().to_string().replace('\\', "/")}),
    )));
    api.push(Response::sse(&tool_call(
        "msg_b",
        "toolu_b",
        "Bash",
        &json!({"command": "make release"}),
    )));
    api.push(Response::sse(&text_response("msg_d", "done")));
    let handler = RecordingPermissionHandler::new(Ok(PermissionDecision::Deny {
        message: "no".to_owned(),
        interrupt: false,
    }));
    let options = scrubbed("cp0758")
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .cwd(&cwd)
        .storage_dir(root.join("store"))
        .setting_sources(ALL)
        .trust_decision(true)
        .additional_directories([&lib])
        .allowed_tools(["Read"])
        .can_use_tool(handler.clone())
        .build()
        .unwrap();
    drain(options, "go").await;
    assert!(
        handler
            .calls()
            .iter()
            .any(|c| c.tool_name == "Bash" && c.input.to_string().contains("make release")),
        "the callback is asked"
    );
    assert!(!holds(&api, "LIB-CANARY-7731"));
    let _ = std::fs::remove_dir_all(root);
}

/// Every file under `dir` with its modification time; empty when `dir` does not exist.
fn listing(dir: &Path) -> Vec<(PathBuf, Option<SystemTime>)> {
    let mut files = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in std::fs::read_dir(&next).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path.clone());
            }
            files.push((path, entry.metadata().ok().and_then(|m| m.modified().ok())));
        }
    }
    files.sort();
    files
}

/// The default storage directory `~/.oxigent` of this host is only read here, never written: the
/// test checks that the session leaves it unchanged. Its own `CLAUDE.md`, if the host has one, is
/// HOME-MEMORY of the scenario.
#[tokio::test]
async fn ts_0808_own_files_under_the_storage_directory() {
    let home_storage = std::env::home_dir().map(|h| h.join(".oxigent"));
    let home_before = home_storage.as_deref().map(listing);
    let home_memory = home_storage
        .as_deref()
        .and_then(|d| std::fs::read_to_string(d.join("CLAUDE.md")).ok())
        .filter(|t| !t.trim().is_empty());
    let root = temp_dir("cp0808");
    let (cwd, tenant) = (root.join("proj"), root.join("tenant-a"));
    std::fs::create_dir_all(&cwd).unwrap();
    std::fs::create_dir_all(&tenant).unwrap();
    std::fs::write(tenant.join("CLAUDE.md"), "TENANT-A-MEMORY\n").unwrap();
    // A sensitive key in the project file, so the trust handler is asked (C001-REQ-0823).
    std::fs::create_dir_all(cwd.join(".claude")).unwrap();
    std::fs::write(
        cwd.join(".claude").join("settings.json"),
        json!({"permissions": {"allow": ["Glob"]}}).to_string(),
    )
    .unwrap();
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_call(
        "msg_b",
        "toolu_b",
        "Bash",
        // A command that writes, so the callback is asked (a read-only one is allowed without it).
        &json!({"command": "touch made.txt"}),
    )));
    api.push(Response::sse(&text_response("msg_d", "done")));
    let rule = |text: &str| PermissionRule::new(text, None).unwrap();
    let updates = vec![
        PermissionUpdate::new(
            PermissionUpdateKind::AddRules {
                behavior: RuleBehavior::Allow,
                rules: vec![rule("WebSearch")],
            },
            UpdateDestination::User,
        ),
        PermissionUpdate::new(
            PermissionUpdateKind::AddRules {
                behavior: RuleBehavior::Allow,
                rules: vec![rule("WebFetch")],
            },
            UpdateDestination::Local,
        ),
    ];
    let handler = RecordingPermissionHandler::new(Ok(PermissionDecision::Allow {
        updated_input: None,
        updates,
    }));
    let options = scrubbed("cp0808")
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .cwd(&cwd)
        .storage_dir(&tenant)
        .persist_session(true)
        .setting_sources(ALL)
        .trust_handler(|_| async { Ok(TrustAnswer::TrustAndRemember) })
        .can_use_tool(handler.clone())
        .build()
        .unwrap();
    drain(options, "go").await;
    assert_eq!(
        handler.calls().len(),
        1,
        "the callback answered the Bash call"
    );
    assert!(tenant.join("settings.json").is_file(), "user settings file");
    assert!(tenant.join("trust.json").is_file(), "trust record");
    let projects: Vec<PathBuf> = std::fs::read_dir(tenant.join("projects"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    assert_eq!(projects.len(), 1);
    assert!(
        projects[0].join("permissions.json").is_file(),
        "saved-permission file"
    );
    let transcripts: Vec<PathBuf> = std::fs::read_dir(projects[0].join("sessions"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "jsonl"))
        .collect();
    assert_eq!(transcripts.len(), 1, "session transcript");
    let first = api.requests()[0].body.to_string();
    assert!(first.contains("TENANT-A-MEMORY"));
    if let Some(memory) = home_memory {
        assert!(
            !first.contains(memory.trim()),
            "the home storage memory file is not read"
        );
    }
    assert_eq!(home_storage.as_deref().map(listing), home_before);
    let _ = std::fs::remove_dir_all(root);
}
