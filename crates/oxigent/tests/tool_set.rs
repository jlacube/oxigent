//! C001-T-066 (C001-TC-067): the built-in tool set through `query()` and the mock Messages API
//! server: the default set and the explicit selection (C001-REQ-0312, C001-REQ-0313), unknown
//! names refused at build (C001-REQ-0314), calls of tools not offered (C001-REQ-0316), the
//! reference names (C001-REQ-0317), Glob and Grep on every platform (C001-REQ-0452) and the init
//! message of a one-shot query (C001-TS-01036). C001-TS-03034 (read-only and mutating built-ins)
//! runs through the dispatcher in `oxigent-tools/tests/tool_classes.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use futures_util::StreamExt;
use oxigent::{
    ConfigErrorKind, Error, Message, Options, OptionsBuilder, PermissionMode, SystemMessage,
    ToolOutput, query, tool,
};
use oxigent_it::mock_api::{MockApi, Response, fixtures};
use serde_json::{Value, json};

const BUILT_INS: [&str; 8] = [
    "Read",
    "Write",
    "Edit",
    "Glob",
    "Grep",
    "Bash",
    "WebFetch",
    "WebSearch",
];

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-toolset-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

/// The "lookup_order" custom tool, counting its runs.
fn lookup_order(runs: &Arc<AtomicUsize>) -> impl oxigent::Tool + 'static {
    let runs = Arc::clone(runs);
    tool(
        "lookup_order",
        "Looks up an order",
        json!({"type": "object", "properties": {"id": {"type": "string"}}}),
        move |_input: Value, _ctx| {
            let runs = Arc::clone(&runs);
            async move {
                runs.fetch_add(1, Ordering::SeqCst);
                Ok(ToolOutput::text("order"))
            }
        },
    )
}

fn builder(api: &MockApi, name: &str) -> OptionsBuilder {
    let cwd = temp(name);
    Options::builder()
        .cwd(&cwd)
        .storage_dir(cwd.join(".store"))
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .settings_json(r#"{"env": {"ANTHROPIC_AUTH_TOKEN": "", "NO_PROXY": "*"}}"#)
}

async fn run(prompt: &str, options: Options) -> Vec<Message> {
    query(prompt, options)
        .map(|m| m.expect("message"))
        .collect()
        .await
}

/// The tool names declared by recorded request `n`.
fn declared(api: &MockApi, n: usize) -> Vec<String> {
    api.requests()[n].body["tools"]
        .as_array()
        .map(|tools| {
            tools
                .iter()
                .filter_map(|t| t["name"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn init_tools(messages: &[Message]) -> Vec<String> {
    match &messages[0] {
        Message::System(SystemMessage::Init(init)) => init.tools.clone(),
        other => panic!("an init message first: {other:?}"),
    }
}

/// A response calling tool `name` with `input` as `id`.
fn call(id: &str, name: &str, input: &Value) -> String {
    let events = [
        json!({"type": "message_start", "message": {"id": "msg_1", "type": "message", "role": "assistant",
            "model": "claude-opus-5-5", "content": [], "stop_reason": null, "stop_sequence": null,
            "usage": {"input_tokens": 10, "output_tokens": 1}}}),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "tool_use", "id": id, "name": name, "input": {}}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta", "partial_json": input.to_string()}}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "message_delta", "delta": {"stop_reason": "tool_use", "stop_sequence": null}, "usage": {"output_tokens": 5}}),
        json!({"type": "message_stop"}),
    ];
    events
        .iter()
        .map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap()))
        .collect()
}

/// The tool result block for `id` in request `n`.
fn result_for(api: &MockApi, n: usize, id: &str) -> Value {
    let body = &api.requests()[n].body;
    body["messages"].as_array().unwrap().last().unwrap()["content"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["type"] == "tool_result" && b["tool_use_id"] == id)
        .cloned()
        .unwrap()
}

#[tokio::test]
async fn ts_03025_and_ts_0498_the_default_tool_set() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(fixtures::TEXT));
    let runs = Arc::new(AtomicUsize::new(0));
    let options = builder(&api, "03025")
        .custom_tool(lookup_order(&runs))
        .build()
        .unwrap();
    let messages = run("Hi", options).await;
    let mut expected: Vec<String> = BUILT_INS.iter().map(|s| (*s).to_owned()).collect();
    expected.push("lookup_order".to_owned());
    assert_eq!(declared(&api, 0), expected);
    assert_eq!(init_tools(&messages), expected);
    // C001-TS-0498: Glob and Grep on this platform (the CI matrix runs Linux, macOS, Windows).
    assert!(expected.contains(&"Glob".to_owned()) && expected.contains(&"Grep".to_owned()));
}

#[tokio::test]
async fn ts_03026_an_explicit_selection() {
    for (selection, tools) in [
        (vec!["Read", "Grep"], vec!["Read", "Grep", "lookup_order"]),
        (vec![], vec!["lookup_order"]),
    ] {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(fixtures::TEXT));
        let runs = Arc::new(AtomicUsize::new(0));
        let options = builder(&api, "03026")
            .custom_tool(lookup_order(&runs))
            .tools(selection.clone())
            .build()
            .unwrap();
        run("Hi", options).await;
        assert_eq!(declared(&api, 0), tools, "{selection:?}");
    }
}

#[tokio::test]
async fn ts_03027_unknown_names_in_the_selection_are_refused() {
    let api = MockApi::start().await.unwrap();
    for name in ["NotebookEdit", "Agent", "read", "lookup_order"] {
        let runs = Arc::new(AtomicUsize::new(0));
        let error = builder(&api, "03027")
            .custom_tool(lookup_order(&runs))
            .tools(["Read", name])
            .build()
            .expect_err(name);
        assert_eq!(error.code(), "ERR-CFG-010", "{name}");
        match error {
            Error::Config(c) => match c.kind {
                ConfigErrorKind::UnknownTool { name: n } => assert_eq!(n, name),
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }
}

#[tokio::test]
async fn ts_03029_an_excluded_built_in_is_not_run() {
    let api = MockApi::start().await.unwrap();
    let cwd = temp("03029");
    let marker = cwd.join("marker");
    let command = format!("touch '{}'", marker.to_string_lossy().replace('\\', "/"));
    api.push(Response::sse(&call(
        "toolu_05",
        "Bash",
        &json!({"command": command}),
    )));
    api.push(Response::sse(fixtures::TEXT));
    let options = Options::builder()
        .cwd(&cwd)
        .storage_dir(cwd.join(".store"))
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .settings_json(r#"{"env": {"ANTHROPIC_AUTH_TOKEN": "", "NO_PROXY": "*"}}"#)
        .tools(["Read"])
        .permission_mode(PermissionMode::BypassPermissions)
        .allow_bypass_permissions(true)
        .build()
        .unwrap();
    run("Make a marker", options).await;
    let result = result_for(&api, 1, "toolu_05");
    assert_eq!(result["is_error"], true);
    assert!(result["content"].to_string().contains("Bash"), "{result}");
    assert!(!marker.exists());
}

#[tokio::test]
async fn ts_03030_unknown_tools_are_answered_with_an_error() {
    for name in ["DeleteAll", "lookup_order", "mcp__x__y"] {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(&call("toolu_06", name, &json!({}))));
        api.push(Response::sse(fixtures::TEXT));
        let options = builder(&api, "03030").build().unwrap();
        run("Go", options).await;
        let result = result_for(&api, 1, "toolu_06");
        assert_eq!(result["is_error"], true, "{name}");
        assert!(result["content"].to_string().contains(name), "{result}");
    }
}

#[tokio::test]
async fn ts_03031_each_built_in_keeps_its_name() {
    for name in BUILT_INS {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(fixtures::TEXT));
        let options = builder(&api, "03031")
            .tools([name])
            .allowed_tools([name])
            .build()
            .unwrap();
        let messages = run("Hi", options).await;
        assert_eq!(declared(&api, 0), vec![name.to_owned()]);
        assert_eq!(init_tools(&messages), vec![name.to_owned()]);
    }
}

#[tokio::test]
async fn ts_01036_the_init_message_of_a_one_shot_query() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(fixtures::TEXT));
    let proj = temp("01036").join("proj");
    std::fs::create_dir_all(&proj).unwrap();
    let options = Options::builder()
        .cwd(&proj)
        .storage_dir(proj.join(".store"))
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .settings_json(r#"{"env": {"ANTHROPIC_AUTH_TOKEN": "", "NO_PROXY": "*"}}"#)
        .custom_tool(tool(
            "echo",
            "Echo",
            json!({"type": "object"}),
            |_: Value, _ctx| async { Ok(ToolOutput::text("e")) },
        ))
        .build()
        .unwrap();
    let messages = run("Hi", options).await;
    let Message::System(SystemMessage::Init(init)) = &messages[0] else {
        panic!("an init message first")
    };
    let table = oxigent_model::table::ModelTable::release().unwrap();
    assert_eq!(init.cwd, proj.to_string_lossy());
    assert_eq!(init.model, table.default_model());
    assert_eq!(init.permission_mode, PermissionMode::Default);
    let mut expected: Vec<String> = BUILT_INS.iter().map(|s| (*s).to_owned()).collect();
    expected.push("echo".to_owned());
    assert_eq!(init.tools, expected);
    assert_eq!(
        init.credential_source,
        oxigent_protocol::CredentialSource::ApiKeyOption
    );
    assert_eq!(init.oxigent_version, env!("CARGO_PKG_VERSION"));
    let Message::Result(result) = messages.last().unwrap() else {
        panic!("a result last")
    };
    assert_eq!(init.session_id, result.session_id);
}

/// C001-TS-0725 (moved here from C001-T-043 by C001-T-131, with the init-message step): a bare
/// deny rule removes the tool from the definitions and the init list; a scoped one does not.
#[tokio::test]
async fn ts_0725_tool_definitions_under_bare_and_scoped_deny_rules() {
    for (rule, tool, present) in [
        ("WebSearch", "WebSearch", false),
        ("WebFetch(domain:example.com)", "WebFetch", true),
    ] {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(fixtures::TEXT));
        let options = builder(&api, "0725")
            .disallowed_tools([rule])
            .build()
            .unwrap();
        let messages = run("Hi", options).await;
        assert_eq!(
            declared(&api, 0).contains(&tool.to_owned()),
            present,
            "{rule}: tool definitions"
        );
        assert_eq!(
            init_tools(&messages).contains(&tool.to_owned()),
            present,
            "{rule}: init message"
        );
    }
}
