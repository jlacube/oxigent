//! C001-TC-074 (C001-T-073): project context in the model requests through `query()` and `Client`
//! against the mock Messages API server, with the Read, Write and Edit tools: C001-TS-1116,
//! C001-TS-1117, C001-TS-1121 to C001-TS-1125, C001-TS-1130 and C001-TS-1131, and C001-TS-1112
//! end to end. The scenarios about the home directory, the managed-policy paths and comment
//! stripping need a crafted home directory or only the loader, and run in
//! `crates/oxigent-core/tests/project_context.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};

use futures_util::StreamExt;
use oxigent::{Client, Message, OptionsBuilder, SettingSource, query};
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_it::sink::RecordingSink;
use serde_json::{Value, json};
use support::{scrubbed, temp_dir, text_response, tool_call, tool_calls};

/// A working directory `<root>/repo/app` and a storage directory `<root>/store`.
struct Tree {
    root: PathBuf,
}

impl Tree {
    fn new(name: &str) -> Self {
        let root = temp_dir(name);
        std::fs::create_dir_all(root.join("repo").join("app")).unwrap();
        Self { root }
    }

    fn path(&self, rel: &str) -> PathBuf {
        rel.split('/')
            .fold(self.root.clone(), |p, part| p.join(part))
    }

    fn write(&self, rel: &str, content: impl AsRef<[u8]>) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn app(&self) -> PathBuf {
        self.path("repo/app")
    }

    fn builder(&self, api: &MockApi) -> OptionsBuilder {
        scrubbed("ctx")
            .api_key("sk-test-0001")
            .base_url(api.base_url())
            .cwd(self.app())
            .storage_dir(self.path("store"))
            .setting_sources([
                SettingSource::User,
                SettingSource::Project,
                SettingSource::Local,
            ])
            .allowed_tools(["Read", "Write", "Edit"])
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

async fn drain(options: oxigent::Options, prompt: &str) {
    let mut stream = query(prompt.to_owned(), options);
    while let Some(item) = stream.next().await {
        item.unwrap();
    }
}

/// The texts of every text block of a request's messages, in order.
fn message_texts(body: &Value) -> Vec<String> {
    let mut texts = Vec::new();
    for message in body["messages"].as_array().unwrap() {
        match &message["content"] {
            Value::String(s) => texts.push(s.clone()),
            Value::Array(blocks) => {
                for block in blocks {
                    if let Some(t) = block["text"].as_str() {
                        texts.push(t.to_owned());
                    }
                }
            }
            _ => {}
        }
    }
    texts
}

fn system_text(body: &Value) -> String {
    body["system"].to_string()
}

fn count(body: &Value, needle: &str) -> usize {
    body["messages"].to_string().matches(needle).count()
}

fn slashed(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

#[tokio::test]
async fn ts_1112_full_load_order_end_to_end() {
    let tree = Tree::new("ctx1112");
    tree.write("store/CLAUDE.md", "U-RULE");
    tree.write("repo/CLAUDE.md", "R-RULE");
    tree.write("repo/.claude/CLAUDE.md", "RC-RULE");
    tree.write("repo/CLAUDE.local.md", "RL-RULE");
    tree.write("repo/app/CLAUDE.md", "A-RULE");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "ok")));
    drain(tree.builder(&api).build().unwrap(), "hello").await;
    let first = &message_texts(&api.requests()[0].body)[0];
    let order: Vec<usize> = ["U-RULE", "R-RULE", "RC-RULE", "RL-RULE", "A-RULE"]
        .iter()
        .map(|m| first.find(m).unwrap_or_else(|| panic!("{m} in {first}")))
        .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{first}");
}

#[tokio::test]
async fn ts_1116_context_block_precedes_the_first_prompt_and_stays_out_of_the_system_prompt() {
    let tree = Tree::new("ctx1116");
    tree.write("repo/app/CLAUDE.md", "Use tabs.");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "ok")));
    drain(tree.builder(&api).build().unwrap(), "Format main.rs").await;
    let body = &api.requests()[0].body;
    let first = &body["messages"][0];
    assert_eq!(first["role"], "user");
    let texts: Vec<&str> = first["content"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|b| b["text"].as_str())
        .collect();
    assert!(texts[0].starts_with("<project-context>") && texts[0].contains("Use tabs."));
    assert_eq!(texts[1], "Format main.rs");
    assert!(!system_text(body).contains("Use tabs."));
}

#[tokio::test]
async fn ts_1117_the_context_block_is_delivered_once_per_session() {
    let tree = Tree::new("ctx1117");
    tree.write("repo/app/CLAUDE.md", "Use tabs.");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "one")));
    api.push(Response::sse(&text_response("msg_2", "two")));
    let (client, mut stream) = Client::connect(tree.builder(&api).build().unwrap())
        .await
        .unwrap();
    for prompt in ["Format main.rs", "Now format lib.rs"] {
        client.send(prompt).await.unwrap();
        while let Some(item) = stream.next().await {
            if matches!(item.unwrap(), Message::Result(_)) {
                break;
            }
        }
    }
    client.close().await.unwrap();
    let body = &api.requests()[1].body;
    assert_eq!(count(body, "Use tabs."), 1);
    let texts = message_texts(body);
    let context = texts.iter().position(|t| t.contains("Use tabs.")).unwrap();
    let prompt = texts.iter().position(|t| t == "Format main.rs").unwrap();
    assert!(context < prompt);
}

/// The subdirectory files of C001-TS-1121.
fn subdirs(tree: &Tree) {
    tree.write("repo/app/src/CLAUDE.md", "S-RULE");
    tree.write("repo/app/src/lib/CLAUDE.md", "L-RULE");
    tree.write("repo/app/src/lib/x.rs", "fn x() {}\n");
    tree.write("repo/app/src/lib/y.rs", "fn y() {}\n");
}

/// Runs a turn whose response holds `calls`, then a final text; returns the requests' bodies.
async fn one_tool_turn(tree: &Tree, calls: &[(&str, &str, Value)]) -> Vec<Value> {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_calls("msg_t", calls, "tool_use")));
    api.push(Response::sse(&text_response("msg_d", "done")));
    drain(tree.builder(&api).build().unwrap(), "go").await;
    api.requests().into_iter().map(|r| r.body).collect()
}

#[tokio::test]
async fn ts_1121_a_file_tool_in_a_subdirectory_loads_each_directory_on_the_way() {
    for tool in ["Read", "Write", "Edit"] {
        let tree = Tree::new("ctx1121");
        subdirs(&tree);
        let input = match tool {
            "Read" => json!({"file_path": "src/lib/x.rs"}),
            "Write" => json!({"file_path": "src/lib/new.rs", "content": "fn n() {}\n"}),
            _ => json!({"file_path": "src/lib/x.rs", "old_string": "fn x", "new_string": "fn z"}),
        };
        // Write and Edit need the file read first (prior-read rule): one Read of the file.
        let mut calls = Vec::new();
        if tool == "Edit" {
            calls.push(("toolu_0", "Read", json!({"file_path": "src/lib/x.rs"})));
        }
        calls.push(("toolu_1", tool, input));
        let bodies = if tool == "Edit" {
            // Read first in its own response, then Edit, then the final text.
            let api = MockApi::start().await.unwrap();
            api.push(Response::sse(&tool_call(
                "msg_r",
                "toolu_0",
                "Read",
                &calls[0].2,
            )));
            api.push(Response::sse(&tool_call(
                "msg_e",
                "toolu_1",
                "Edit",
                &calls[1].2,
            )));
            api.push(Response::sse(&text_response("msg_d", "done")));
            drain(tree.builder(&api).build().unwrap(), "go").await;
            let bodies: Vec<Value> = api.requests().into_iter().map(|r| r.body).collect();
            assert!(
                !bodies[2]["messages"]
                    .to_string()
                    .contains("is_error\":true"),
                "{tool}: the edit succeeded"
            );
            bodies
        } else {
            one_tool_turn(&tree, &calls).await
        };
        let first = bodies[0]["messages"].to_string();
        assert!(
            !first.contains("S-RULE") && !first.contains("L-RULE"),
            "{tool}"
        );
        let next = &bodies[1];
        assert_eq!(count(next, "S-RULE"), 1, "{tool}");
        assert_eq!(count(next, "L-RULE"), 1, "{tool}");
    }
}

#[tokio::test]
async fn ts_1122_a_loaded_subdirectory_is_not_loaded_again() {
    let tree = Tree::new("ctx1122");
    subdirs(&tree);
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_x",
        "Read",
        &json!({"file_path": "src/lib/x.rs"}),
    )));
    api.push(Response::sse(&tool_call(
        "msg_2",
        "toolu_y",
        "Read",
        &json!({"file_path": "src/lib/y.rs"}),
    )));
    api.push(Response::sse(&text_response("msg_3", "done")));
    drain(tree.builder(&api).build().unwrap(), "go").await;
    let last = &api.requests()[2].body;
    assert_eq!(count(last, "S-RULE"), 1);
    assert_eq!(count(last, "L-RULE"), 1);
}

#[tokio::test]
async fn ts_1123_concurrent_reads_in_one_subdirectory_load_its_context_once() {
    let tree = Tree::new("ctx1123");
    tree.write("repo/app/src/lib/CLAUDE.md", "L-RULE");
    for name in ["a", "b", "c", "d"] {
        tree.write(&format!("repo/app/src/lib/{name}.rs"), "fn f() {}\n");
    }
    let calls: Vec<(String, Value)> = ["a", "b", "c", "d"]
        .iter()
        .map(|n| {
            (
                format!("toolu_{n}"),
                json!({"file_path": format!("src/lib/{n}.rs")}),
            )
        })
        .collect();
    let calls: Vec<(&str, &str, Value)> = calls
        .iter()
        .map(|(id, input)| (id.as_str(), "Read", input.clone()))
        .collect();
    let bodies = one_tool_turn(&tree, &calls).await;
    assert_eq!(count(&bodies[1], "L-RULE"), 1);
}

#[tokio::test]
async fn ts_1124_files_outside_the_working_directory_load_no_context() {
    let tree = Tree::new("ctx1124");
    tree.write("repo/other/CLAUDE.md", "OUTSIDE-RULE");
    tree.write("repo/other/y.rs", "fn y() {}\n");
    tree.write("shared/CLAUDE.md", "OUTSIDE-RULE");
    tree.write("shared/z.txt", "z\n");
    std::fs::create_dir_all(tree.path("repo/app/src")).unwrap();
    let shared = tree.path("shared");
    for path in [
        "../other/y.rs".to_owned(),
        "src/../../other/y.rs".to_owned(),
        slashed(&shared.join("z.txt")),
    ] {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(&tool_call(
            "msg_1",
            "toolu_o",
            "Read",
            &json!({"file_path": path}),
        )));
        api.push(Response::sse(&text_response("msg_2", "done")));
        let options = tree
            .builder(&api)
            .additional_directories([tree.path("repo/other"), shared.clone()])
            .build()
            .unwrap();
        drain(options, "go").await;
        let next = &api.requests()[1].body;
        assert!(
            !next["messages"].to_string().contains("is_error\":true"),
            "{path}: the read succeeded"
        );
        assert_eq!(count(next, "OUTSIDE-RULE"), 0, "{path}");
    }
}

#[tokio::test]
async fn ts_1125_a_file_directly_in_the_working_directory_adds_no_context() {
    let tree = Tree::new("ctx1125");
    tree.write("repo/app/CLAUDE.md", "A-RULE");
    tree.write("repo/app/main.rs", "fn main() {}\n");
    let bodies = one_tool_turn(
        &tree,
        &[("toolu_m", "Read", json!({"file_path": "main.rs"}))],
    )
    .await;
    let next = &bodies[1];
    assert_eq!(count(next, "<project-context>"), 1, "only the start block");
    assert_eq!(count(next, "A-RULE"), 1);
}

#[tokio::test]
async fn ts_1130_the_bad_file_is_skipped_with_a_warning_and_the_others_load() {
    let tree = Tree::new("ctx1130");
    tree.write("repo/CLAUDE.md", "R-RULE");
    tree.write("repo/app/CLAUDE.md", [0xFF, 0xFE, 0x00, 0x41]);
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "ok")));
    let sink = RecordingSink::new();
    drain(
        tree.builder(&api)
            .diagnostics(sink.clone())
            .build()
            .unwrap(),
        "hello",
    )
    .await;
    assert_eq!(
        api.requests().len(),
        1,
        "the mock receives the first request"
    );
    assert!(
        api.requests()[0].body["messages"]
            .to_string()
            .contains("R-RULE")
    );
    let bad = tree.path("repo/app/CLAUDE.md").display().to_string();
    let warnings: Vec<String> = sink
        .records()
        .into_iter()
        .filter(|d| d.code.as_deref() == Some("context.file_unreadable"))
        .map(|d| d.message)
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains(&bad), "{warnings:?} names {bad}");
}

#[tokio::test]
async fn ts_1131_a_bad_subdirectory_file_loaded_on_demand_is_skipped_with_a_warning() {
    let tree = Tree::new("ctx1131");
    tree.write("repo/app/src/CLAUDE.md", [0xFF, 0xFE, 0x00, 0x41]);
    tree.write("repo/app/src/x.rs", "fn x() {}\n");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_x",
        "Read",
        &json!({"file_path": "src/x.rs"}),
    )));
    api.push(Response::sse(&text_response("msg_2", "done")));
    let sink = RecordingSink::new();
    drain(
        tree.builder(&api)
            .diagnostics(sink.clone())
            .build()
            .unwrap(),
        "go",
    )
    .await;
    let requests = api.requests();
    assert_eq!(requests.len(), 2, "the mock receives the next request");
    assert!(requests[1].body["messages"].to_string().contains("fn x()"));
    let bad = tree.path("repo/app/src/CLAUDE.md").display().to_string();
    assert!(
        sink.records()
            .iter()
            .any(|d| d.code.as_deref() == Some("context.file_unreadable")
                && d.message.contains(&bad)),
        "{:?}",
        sink.messages()
    );
}
