//! Extension of C001-TC-018 (C001-T-116): custom tools registered on the options builder through
//! the public `Tool` trait and the `tool()` closure constructor (C001-REQ-0301 to C001-REQ-0306,
//! C001-REQ-0324). C001-TS-03001, C001-TS-03003 to C001-TS-03006, C001-TS-03044.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/tests/support/mod.rs"]
mod support;

use oxigent::{BoxFuture, ConfigErrorKind, Error, Tool, ToolContext, ToolError, ToolOutput, tool};
use oxigent_it::mock_api::{MockApi, Response};
use serde_json::{Value, json};
use support::{against, run, scrubbed, text_response, tool_call};

/// "lookup_order", implemented through the `Tool` trait.
struct LookupOrder {
    schema: Value,
}

impl Tool for LookupOrder {
    fn name(&self) -> &str {
        "lookup_order"
    }

    fn description(&self) -> &str {
        "Looks up an order"
    }

    fn input_schema(&self) -> &Value {
        &self.schema
    }

    fn read_only(&self) -> bool {
        true
    }

    fn call(
        &self,
        input: Value,
        _ctx: ToolContext,
    ) -> BoxFuture<'_, Result<ToolOutput, ToolError>> {
        Box::pin(async move { Ok(ToolOutput::text(format!("order {} shipped", input["id"]))) })
    }
}

fn order_schema() -> Value {
    json!({"type": "object", "properties": {"id": {"type": "integer"}}, "required": ["id"]})
}

/// A tool with this name and schema whose handler returns "ok".
fn named(name: &str, schema: Value) -> impl Tool {
    tool(name, "A tool", schema, |_, _| async {
        Ok(ToolOutput::text("ok"))
    })
}

fn kind(error: &Error) -> &ConfigErrorKind {
    match error {
        Error::Config(c) => &c.kind,
        other => panic!("a configuration error: {other:?}"),
    }
}

#[tokio::test]
async fn ts_03001_a_tool_registered_on_the_query_options() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_1",
        "lookup_order",
        &json!({"id": 7}),
    )));
    api.push(Response::sse(&text_response("msg_2", "Shipped")));
    let options = against(&api.base_url(), "03001")
        .custom_tool(LookupOrder {
            schema: order_schema(),
        })
        .allowed_tools(["lookup_order"])
        .build()
        .unwrap();
    run("Find order 7", options).await;
    let requests = api.requests();
    assert_eq!(requests.len(), 2);
    for request in &requests {
        let tools = request.body["tools"].as_array().unwrap();
        let definition = tools
            .iter()
            .find(|t| t["name"] == "lookup_order")
            .expect("listed");
        assert_eq!(definition["description"], "Looks up an order");
        assert_eq!(definition["input_schema"], order_schema());
    }
}

#[tokio::test]
async fn ts_03003_invalid_reserved_and_duplicate_tool_names_are_rejected() {
    let long = "a".repeat(65);
    for name in ["", long.as_str(), "has space", "dot.name", "café"] {
        let error = scrubbed("03003")
            .custom_tool(named(name, json!({"type": "object"})))
            .build()
            .expect_err(name);
        assert_eq!(error.code(), "ERR-CFG-006", "{name:?}");
        assert_eq!(
            *kind(&error),
            ConfigErrorKind::InvalidToolName {
                name: name.to_owned()
            }
        );
    }
    let error = scrubbed("03003")
        .custom_tool(named("lookup_order", json!({"type": "object"})))
        .custom_tool(named("lookup_order", json!({"type": "object"})))
        .build()
        .expect_err("duplicate");
    assert_eq!(error.code(), "ERR-CFG-007");
    assert_eq!(
        *kind(&error),
        ConfigErrorKind::DuplicateToolName {
            name: "lookup_order".into()
        }
    );
    for name in ["Read", "Bash"] {
        let error = scrubbed("03003")
            .custom_tool(named(name, json!({"type": "object"})))
            .build()
            .expect_err(name);
        assert_eq!(error.code(), "ERR-CFG-008", "{name}");
        assert_eq!(
            *kind(&error),
            ConfigErrorKind::ReservedToolName {
                name: name.to_owned()
            }
        );
    }
}

#[test]
fn ts_03004_valid_tool_names_are_accepted() {
    let long = "a".repeat(64);
    for name in ["x", long.as_str(), "a-b_C9", "read"] {
        scrubbed("03004")
            .custom_tool(named(name, json!({"type": "object"})))
            .build()
            .expect(name);
    }
}

#[test]
fn ts_03005_invalid_schemas_are_rejected() {
    let schemas = [
        json!({"type": "string"}),
        json!({"type": "array"}),
        json!({"properties": {}}),
        json!([]),
        json!(true),
        json!({"$schema": "http://json-schema.org/draft-04/schema#", "type": "object"}),
        json!({"$schema": "https://example.com/my-schema", "type": "object"}),
        json!({"type": "object", "properties": {"a": {"type": 7}}}),
        json!({"type": "object", "properties": {"a": {"type": "string", "pattern": "("}}}),
        json!({"$schema": "http://json-schema.org/draft-07/schema#", "type": "object", "required": "a"}),
    ];
    for schema in schemas {
        let error = scrubbed("03005")
            .custom_tool(named("bad_tool", schema.clone()))
            .build()
            .expect_err("rejected");
        assert_eq!(error.code(), "ERR-CFG-009", "{schema}");
        match kind(&error) {
            ConfigErrorKind::InvalidInputSchema { tool, .. } => assert_eq!(tool, "bad_tool"),
            other => panic!("{schema}: {other:?}"),
        }
    }
}

#[test]
fn ts_03006_valid_schemas_are_accepted() {
    let schemas = [
        json!({"type": "object"}),
        json!({"$schema": "https://json-schema.org/draft/2020-12/schema", "type": "object",
            "$defs": {"id": {"type": "string"}}}),
        json!({"$schema": "http://json-schema.org/draft-07/schema#", "type": "object",
            "definitions": {"id": {"type": "string"}}}),
        json!({"type": "object", "x-ui-hint": "compact"}),
    ];
    for schema in schemas {
        scrubbed("03006")
            .custom_tool(named("ok_tool", schema.clone()))
            .build()
            .unwrap_or_else(|e| panic!("{schema}: {e}"));
    }
}

#[tokio::test]
async fn ts_03044_a_tool_declared_with_the_closure_constructor() {
    let schema = json!({"type": "object", "properties": {"a": {"type": "number"}, "b": {"type": "number"}},
        "required": ["a", "b"]});
    let add = tool(
        "add",
        "Adds two numbers",
        schema.clone(),
        |input: Value, _ctx| async move {
            let sum = input["a"].as_f64().unwrap_or(0.0) + input["b"].as_f64().unwrap_or(0.0);
            Ok(ToolOutput::text(format!("{sum}")))
        },
    );
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_add",
        "add",
        &json!({"a": 2, "b": 3}),
    )));
    api.push(Response::sse(&text_response("msg_2", "5")));
    let options = against(&api.base_url(), "03044")
        .custom_tool(add)
        .allowed_tools(["add"])
        .build()
        .unwrap();
    run("Add 2 and 3", options).await;
    let requests = api.requests();
    // The default built-in tools come first (C001-T-066); the custom tool follows them.
    let definition = requests[0].body["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "add")
        .expect("the add definition");
    assert_eq!(definition["description"], "Adds two numbers");
    assert_eq!(definition["input_schema"], schema);
    let last = requests[1].body["messages"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    let result = &last["content"][0];
    assert_eq!(result["type"], "tool_result");
    assert_eq!(result["tool_use_id"], "toolu_add");
    let text = result["content"][0]["text"].as_str().unwrap_or_default();
    assert_eq!(text, "5");
}
