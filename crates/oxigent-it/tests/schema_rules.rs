//! C001-TC-107 (C001-T-116): the schema-reference and pattern rules of custom-tool input schemas
//! through the options builder and `query()` (C001-REQ-0325, C001-REQ-0326; C001-ADR-004 items 5
//! and 6). External references are rejected without any lookup, connection or file read;
//! in-document references resolve in memory; look-around and backreferences are rejected; a
//! nested-quantifier pattern checks a hostile input in linear time. C001-TS-03050 to
//! C001-TS-03054.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use oxigent::{ConfigErrorKind, Error, ToolOutput, tool};
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_model::net::test_connector::{self, RecordingConnector};
use serde_json::{Value, json};
use support::{against, run, scrubbed, text_response, tool_call};

/// The recording connector is process-wide: the tests run one at a time.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Installs a recording connector for the scope of a test.
struct Installed(Arc<RecordingConnector>);

impl Installed {
    fn new(connector: RecordingConnector) -> Self {
        let connector = Arc::new(connector);
        test_connector::install(Arc::clone(&connector));
        Self(connector)
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        test_connector::uninstall();
    }
}

/// The reason of the ERR-CFG-009 error for tool `name` with `schema`.
fn rejection(name: &str, schema: Value) -> String {
    let error = scrubbed("schema-rules")
        .custom_tool(tool(name, "A tool", schema.clone(), |_, _| async {
            Ok(ToolOutput::text("ok"))
        }))
        .build()
        .expect_err("rejected");
    assert_eq!(error.code(), "ERR-CFG-009", "{schema}");
    match error {
        Error::Config(c) => match c.kind {
            ConfigErrorKind::InvalidInputSchema { tool, reason } => {
                assert_eq!(tool, name);
                reason
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn accepted(name: &str, schema: Value) {
    scrubbed("schema-rules")
        .custom_tool(tool(name, "A tool", schema.clone(), |_, _| async {
            Ok(ToolOutput::text("ok"))
        }))
        .build()
        .unwrap_or_else(|e| panic!("{schema}: {e}"));
}

#[tokio::test]
async fn ts_03050_external_references_are_rejected_without_being_fetched_or_read() {
    let _serial = SERIAL.lock().await;
    // A page server that would serve {"type":"string"} for "/a.json", reachable through the
    // connector's name table.
    let pages = MockApi::start().await.unwrap();
    for _ in 0..4 {
        pages.push(Response::json(200, &json!({"type": "string"})));
    }
    let test_ip = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 10));
    let connector = RecordingConnector::new()
        .host("schemas.example.test", &[test_ip])
        .route(SocketAddr::new(test_ip, 443), pages.address())
        .route(SocketAddr::new(test_ip, 80), pages.address());
    let installed = Installed::new(connector);
    // Files: "<T>/a.json" exists, "<T>/missing.json" does not, and "other.json" is in the current
    // directory.
    let t = support::temp_dir("03050");
    std::fs::write(t.join("a.json"), r#"{"type":"string"}"#).unwrap();
    let other = std::env::current_dir().unwrap().join("other.json");
    std::fs::write(&other, r#"{"$defs":{"a":{"type":"string"}}}"#).unwrap();
    let file_url = |name: &str| {
        let path = t.join(name).to_string_lossy().replace('\\', "/");
        let path = path.trim_start_matches('/').to_owned();
        format!("file:///{path}")
    };
    let refs = [
        "https://schemas.example.test/a.json".to_owned(),
        "http://schemas.example.test/a.json".to_owned(),
        file_url("a.json"),
        file_url("missing.json"),
        "other.json#/$defs/a".to_owned(),
    ];
    for reference in &refs {
        let reason = rejection(
            "ref_tool",
            json!({"type": "object", "properties": {"a": {"$ref": reference}}}),
        );
        assert!(reason.contains(reference.as_str()), "{reference}: {reason}");
    }
    let _ = std::fs::remove_file(&other);
    assert!(
        installed.0.records().is_empty(),
        "{:?}",
        installed.0.records()
    );
    assert!(pages.requests().is_empty());
}

#[tokio::test]
async fn ts_03051_in_document_references_resolve_in_memory() {
    let _serial = SERIAL.lock().await;
    let installed = Installed::new(RecordingConnector::new());
    let schemas = [
        json!({"type": "object", "$defs": {"id": {"type": "string"}},
            "properties": {"a": {"$ref": "#/$defs/id"}}}),
        json!({"$schema": "http://json-schema.org/draft-07/schema#", "type": "object",
            "definitions": {"id": {"type": "string"}}, "properties": {"a": {"$ref": "#/definitions/id"}}}),
        json!({"type": "object", "$defs": {"id": {"$anchor": "idref", "type": "string"}},
            "properties": {"a": {"$ref": "#idref"}}}),
        json!({"type": "object", "$defs": {"id": {"$id": "https://schemas.example.test/id", "type": "string"}},
            "properties": {"a": {"$ref": "https://schemas.example.test/id"}}}),
    ];
    for schema in schemas {
        accepted("ref_tool", schema);
    }
    assert!(installed.0.records().is_empty());
}

/// Whether the reason names the expression, as written or JSON-escaped (the validator quotes it).
fn names(reason: &str, regex: &str) -> bool {
    let escaped = serde_json::to_string(regex).unwrap();
    reason.contains(regex) || reason.contains(escaped.trim_matches('"'))
}

#[tokio::test]
async fn ts_03052_look_around_and_backreferences_are_rejected() {
    let _serial = SERIAL.lock().await;
    let pattern = |regex: &str| json!({"type": "object", "properties": {"s": {"type": "string", "pattern": regex}}});
    for regex in [
        "(?=a)b",
        "(?!a)b",
        "(?<=a)b",
        "(?<!a)b",
        r"(a)\1",
        r"(?<n>a)\k<n>",
    ] {
        let reason = rejection("pat_tool", pattern(regex));
        assert!(names(&reason, regex), "{regex}: {reason}");
    }
    let reason = rejection(
        "pat_tool",
        json!({"type": "object", "patternProperties": {"^(?=x)": {"type": "string"}}}),
    );
    assert!(names(&reason, "^(?=x)"), "{reason}");
}

#[tokio::test]
async fn ts_03053_regular_expressions_without_look_around_or_backreference_are_accepted() {
    let _serial = SERIAL.lock().await;
    for regex in ["^[a-z]+$", r"^\d{3}-\d{4}$", "^(?:ab)+$", r"^\(\?=x\)$"] {
        accepted(
            "pat_tool",
            json!({"type": "object", "properties": {"s": {"type": "string", "pattern": regex}}}),
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn ts_03054_a_nested_quantifier_pattern_checks_a_hostile_input_in_linear_time() {
    let _serial = SERIAL.lock().await;
    let api = MockApi::start().await.unwrap();
    let hostile = format!("{}!", "a".repeat(100_000));
    api.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_pat",
        "pat_tool",
        &json!({"s": hostile}),
    )));
    api.push(Response::sse(&text_response("msg_2", "Done")));
    let ran = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&ran);
    let pat_tool = tool(
        "pat_tool",
        "Checks a string",
        json!({"type": "object", "properties": {"s": {"type": "string", "pattern": "^(a+)+$"}}}),
        move |_, _| {
            counter.fetch_add(1, Ordering::SeqCst);
            async { Ok(ToolOutput::text("ran")) }
        },
    );
    let options = against(&api.base_url(), "03054")
        .custom_tool(pat_tool)
        .allowed_tools(["pat_tool"])
        .build()
        .unwrap();
    // Poll the request log every millisecond: the time from request 1 to request 2 bounds the
    // time from the end of response 1 to request 2 from above.
    let api = Arc::new(api);
    let poller = {
        let api = Arc::clone(&api);
        tokio::spawn(async move {
            let mut first = None;
            loop {
                let n = api.requests().len();
                if n >= 1 && first.is_none() {
                    first = Some(Instant::now());
                }
                if n >= 2 {
                    return first.map(|t| t.elapsed());
                }
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
    };
    tokio::time::timeout(Duration::from_secs(30), run("Use the tool", options))
        .await
        .expect("the query ends in time");
    let gap = tokio::time::timeout(Duration::from_secs(5), poller)
        .await
        .expect("poller ends")
        .expect("joined")
        .expect("request 1 seen");
    assert!(
        gap < Duration::from_secs(1),
        "request 2 came {gap:?} after request 1"
    );
    assert_eq!(ran.load(Ordering::SeqCst), 0, "the handler did not run");
    let requests = api.requests();
    assert_eq!(requests.len(), 2);
    let last = requests[1].body["messages"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    let result = &last["content"][0];
    assert_eq!(result["type"], "tool_result");
    assert_eq!(result["tool_use_id"], "toolu_pat");
    assert_eq!(result["is_error"], true);
}
