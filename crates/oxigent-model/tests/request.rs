//! Golden request bodies of C001-TC-012 (C001-T-014): thinking modes and budget, effort,
//! unsupported parameters left out, cache markers, and a stable prefix across requests. The
//! bodies are read back from the mocked model client's request log.

#![cfg(feature = "mock")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::request::{
    InvalidThinkingBudget, RequestParts, Thinking, assemble, check_thinking,
};
use oxigent_model::seam::{ModelClient, ModelRequest};
use oxigent_model::table::{Effort, ModelTable};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

fn table() -> &'static ModelTable {
    ModelTable::release().expect("table")
}

fn hello() -> Vec<Value> {
    vec![json!({"role": "user", "content": "Hi"})]
}

/// Sends the body through the mocked client and returns it from the request log.
async fn sent(request: ModelRequest) -> Value {
    let mock = MockModelClient::new();
    mock.push(Turn::text("m", "ok"));
    let _ = mock.send(request, CancellationToken::new()).await;
    mock.requests().remove(0).body
}

fn markers(body: &Value) -> Vec<Value> {
    fn walk(v: &Value, out: &mut Vec<Value>) {
        match v {
            Value::Object(map) => {
                if let Some(marker) = map.get("cache_control") {
                    out.push(marker.clone());
                }
                map.values().for_each(|x| walk(x, out));
            }
            Value::Array(items) => items.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(body, &mut out);
    out
}

#[tokio::test]
async fn request_golden_default_body() {
    let messages = hello();
    let tools =
        [json!({"name": "Read", "description": "Read a file", "input_schema": {"type": "object"}})];
    let assembled = assemble(
        table(),
        &RequestParts {
            model: "claude-opus-5-5",
            system: "You are oxigent.",
            tools: &tools,
            messages: &messages,
            ..RequestParts::default()
        },
    );
    assert!(assembled.left_out.is_empty());
    assert_eq!(
        sent(assembled.request).await,
        json!({
            "model": "claude-opus-5-5",
            "max_tokens": 128000,
            "stream": true,
            "tools": [{"name": "Read", "description": "Read a file", "input_schema": {"type": "object"}}],
            "system": [{"type": "text", "text": "You are oxigent.", "cache_control": {"type": "ephemeral"}}],
            "messages": [{"role": "user", "content": [
                {"type": "text", "text": "Hi", "cache_control": {"type": "ephemeral"}}
            ]}],
            "thinking": {"type": "adaptive"}
        })
    );
}

#[tokio::test]
async fn request_golden_thinking_modes_and_budget() {
    let messages = hello();
    let body = |model: &'static str, thinking| {
        assemble(
            table(),
            &RequestParts {
                model,
                system: "s",
                messages: &messages,
                thinking,
                ..RequestParts::default()
            },
        )
    };
    let enabled = body(
        "claude-haiku-4-5",
        Some(Thinking::Enabled {
            budget_tokens: 2048,
        }),
    );
    assert_eq!(
        sent(enabled.request).await["thinking"],
        json!({"type": "enabled", "budget_tokens": 2048})
    );
    let disabled = body("claude-opus-4-8", Some(Thinking::Disabled));
    assert_eq!(
        sent(disabled.request).await["thinking"],
        json!({"type": "disabled"})
    );
    // Haiku 4.5 offers no adaptive thinking: no default, and an explicit adaptive is left out.
    let default = body("claude-haiku-4-5", None);
    assert!(sent(default.request).await.get("thinking").is_none());
    let adaptive = body("claude-haiku-4-5", Some(Thinking::Adaptive));
    assert_eq!(adaptive.left_out.len(), 1);
    assert_eq!(
        adaptive.left_out[0].to_string(),
        "thinking (adaptive) is not supported by claude-haiku-4-5; left out"
    );
    assert!(sent(adaptive.request).await.get("thinking").is_none());
    // Opus 5.5 takes no budget.
    let budget = body(
        "claude-opus-5-5",
        Some(Thinking::Enabled {
            budget_tokens: 4096,
        }),
    );
    assert_eq!(budget.left_out[0].parameter, "thinking (enabled)");
    assert!(sent(budget.request).await.get("thinking").is_none());

    assert_eq!(
        check_thinking(Thinking::Enabled {
            budget_tokens: 1023
        }),
        Err(InvalidThinkingBudget {
            budget_tokens: 1023
        })
    );
    assert_eq!(
        InvalidThinkingBudget { budget_tokens: 5 }.to_string(),
        "thinking budget must be at least 1024 tokens, got 5"
    );
    assert!(check_thinking(Thinking::Adaptive).is_ok());
}

#[tokio::test]
async fn request_golden_effort_and_unsupported_levels() {
    let messages = hello();
    let body = |model: &'static str, effort| {
        assemble(
            table(),
            &RequestParts {
                model,
                system: "s",
                messages: &messages,
                effort: Some(effort),
                ..RequestParts::default()
            },
        )
    };
    let xhigh = body("claude-opus-5-5", Effort::Xhigh);
    assert_eq!(
        sent(xhigh.request).await["output_config"],
        json!({"effort": "xhigh"})
    );
    let no_xhigh = body("claude-opus-4-6", Effort::Xhigh);
    assert_eq!(no_xhigh.left_out[0].parameter, "effort (xhigh)");
    assert!(sent(no_xhigh.request).await.get("output_config").is_none());
    let max = body("claude-opus-4-6", Effort::Max);
    assert_eq!(
        sent(max.request).await["output_config"],
        json!({"effort": "max"})
    );
    let none = body("claude-haiku-4-5", Effort::Low);
    assert_eq!(none.left_out.len(), 1);
}

#[tokio::test]
async fn request_golden_model_outside_the_table() {
    let messages = hello();
    let assembled = assemble(
        table(),
        &RequestParts {
            model: "gateway/custom-model",
            system: "s",
            messages: &messages,
            thinking: Some(Thinking::Adaptive),
            effort: Some(Effort::High),
            ..RequestParts::default()
        },
    );
    assert!(
        assembled.left_out.is_empty(),
        "sent unchanged for an unknown model"
    );
    let body = sent(assembled.request).await;
    assert_eq!(body["max_tokens"], 32000);
    assert_eq!(body["thinking"], json!({"type": "adaptive"}));
    assert_eq!(body["output_config"], json!({"effort": "high"}));
    let default = assemble(
        table(),
        &RequestParts {
            model: "gateway/custom-model",
            system: "s",
            messages: &messages,
            ..RequestParts::default()
        },
    );
    assert!(sent(default.request).await.get("thinking").is_none());
}

#[tokio::test]
async fn request_golden_project_context_and_cache_markers() {
    let messages = vec![
        json!({"role": "user", "content": [{"type": "text", "text": "Fix the bug"}]}),
        json!({"role": "assistant", "content": [{"type": "text", "text": "Looking."}]}),
        json!({"role": "user", "content": [{"type": "tool_result", "tool_use_id": "t1", "content": "ok", "is_error": false}]}),
    ];
    let assembled = assemble(
        table(),
        &RequestParts {
            model: "claude-sonnet-5-5",
            system: "sys",
            project_context: Some("# CLAUDE.md\nUse tabs."),
            messages: &messages,
            ..RequestParts::default()
        },
    );
    let body = sent(assembled.request).await;
    assert_eq!(body["system"], json!([{"type": "text", "text": "sys"}]));
    assert_eq!(
        body["messages"][0]["content"][0],
        json!({"type": "text", "text": "<project-context># CLAUDE.md\nUse tabs.</project-context>",
               "cache_control": {"type": "ephemeral"}})
    );
    assert_eq!(
        body["messages"][0]["content"][1],
        json!({"type": "text", "text": "Fix the bug"})
    );
    assert_eq!(
        body["messages"][2]["content"][0]["cache_control"],
        json!({"type": "ephemeral"})
    );
    let all = markers(&body);
    assert_eq!(all.len(), 2);
    assert!(all.len() <= 4);
    assert!(
        all.iter().all(|m| *m == json!({"type": "ephemeral"})),
        "no 1-hour lifetime"
    );
}

#[tokio::test]
async fn request_two_consecutive_requests_share_their_prefix() {
    let tools = [json!({"name": "Bash", "input_schema": {"type": "object"}})];
    let mut conversation = hello();
    let first = sent(
        assemble(
            table(),
            &RequestParts {
                model: "claude-opus-5-5",
                system: "sys",
                project_context: Some("ctx"),
                tools: &tools,
                messages: &conversation,
                ..RequestParts::default()
            },
        )
        .request,
    )
    .await;
    conversation.push(json!({"role": "assistant", "content": [{"type": "text", "text": "Hello"}]}));
    conversation.push(json!({"role": "user", "content": "Next"}));
    let second = sent(
        assemble(
            table(),
            &RequestParts {
                model: "claude-opus-5-5",
                system: "sys",
                project_context: Some("ctx"),
                tools: &tools,
                messages: &conversation,
                ..RequestParts::default()
            },
        )
        .request,
    )
    .await;
    let text = |v: &Value| serde_json::to_string(v).expect("serialises");
    assert_eq!(text(&first["tools"]), text(&second["tools"]));
    assert_eq!(text(&first["system"]), text(&second["system"]));
    // The first message is identical up to the moving marker 2: without that marker on the first
    // request's last block, its bytes equal the second request's first message.
    let mut earlier = first["messages"][0].clone();
    let blocks = earlier["content"].as_array_mut().expect("blocks");
    blocks
        .last_mut()
        .expect("block")
        .as_object_mut()
        .expect("object")
        .remove("cache_control");
    assert_eq!(text(&earlier), text(&second["messages"][0]));
    for key in ["model", "max_tokens", "stream", "thinking"] {
        assert_eq!(first[key], second[key], "{key}");
    }
}

/// A table with one model per disabled-thinking rule of C001-IF-015, each offering `efforts`.
fn rule_table(efforts: &[&str]) -> ModelTable {
    let model = |rule: Option<&str>| {
        let mut thinking = json!({"adaptive": true, "enabled": false});
        if let Some(rule) = rule {
            thinking["disabled"] = json!(rule);
        }
        json!({"context_window": 1000, "max_output_tokens": 100, "thinking": thinking,
               "effort": efforts, "prior_read": "relaxed"})
    };
    let text = json!({
        "version": 1, "default_model": "absent",
        "aliases": {"opus": "absent", "sonnet": "absent", "haiku": "absent"},
        "models": {
            "accepted": model(Some("accepted")),
            "absent": model(None),
            "rejected": model(Some("rejected")),
            "up_to_effort_high": model(Some("up_to_effort_high")),
        }
    })
    .to_string();
    ModelTable::parse(&text).expect("valid")
}

/// Assembles a request with thinking disabled and `effort` on `model` of `table`.
async fn disabled_with(table: &ModelTable, model: &str, effort: Effort) -> (Value, Vec<String>) {
    let assembled = assemble(
        table,
        &RequestParts {
            model,
            system: "S",
            project_context: None,
            tools: &[],
            messages: &hello(),
            thinking: Some(Thinking::Disabled),
            effort: Some(effort),
        },
    );
    let left_out = assembled
        .left_out
        .iter()
        .map(|u| u.parameter.clone())
        .collect();
    (sent(assembled.request).await, left_out)
}

/// C001-TS-02095 (module level, golden bodies): the disabled-thinking rule of the model table
/// decides with the effort the request carries (Q-modeltable-01, defect D-002).
#[tokio::test]
async fn request_golden_disabled_thinking_by_the_table_rule_ts_02095() {
    let table = rule_table(&["low", "medium", "high", "xhigh", "max"]);
    let rows = [
        ("accepted", Effort::Max, true),
        ("absent", Effort::Max, true),
        ("rejected", Effort::Low, false),
        ("up_to_effort_high", Effort::High, true),
        ("up_to_effort_high", Effort::Xhigh, false),
        ("up_to_effort_high", Effort::Max, false),
    ];
    for (rule, effort, sent_disabled) in rows {
        let (body, left_out) = disabled_with(&table, rule, effort).await;
        let row = format!("{rule} {effort:?}");
        if sent_disabled {
            assert_eq!(body["thinking"], json!({"type": "disabled"}), "{row}");
            assert!(left_out.is_empty(), "{row}: {left_out:?}");
        } else {
            assert!(body.get("thinking").is_none(), "{row}: {body}");
            assert_eq!(left_out.len(), 1, "{row}: {left_out:?}");
            assert!(left_out[0].contains("thinking"), "{row}: {left_out:?}");
        }
        let text = match effort {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
            Effort::Xhigh => "xhigh",
            Effort::Max => "max",
        };
        assert_eq!(
            body["output_config"]["effort"], text,
            "{row}: the effort is sent"
        );
    }
}

/// C001-TS-02096 (`@unit`, D-015, Q-ts02096level-01): against a model table the test builds in
/// the C001-IF-015 form, an effort level the table does not offer is left out first and does not
/// count against disabled thinking.
#[tokio::test]
async fn request_golden_an_effort_left_out_does_not_count_ts_02096() {
    let table = rule_table(&["low", "medium", "high"]);
    let (body, left_out) = disabled_with(&table, "up_to_effort_high", Effort::Max).await;
    assert!(body.get("output_config").is_none(), "{body}");
    assert_eq!(body["thinking"], json!({"type": "disabled"}), "{body}");
    // Every entry request assembly returns carries the one code `model.unsupported_parameter`.
    assert_eq!(
        oxigent_model::request::UnsupportedParameter::CODE,
        "model.unsupported_parameter"
    );
    assert_eq!(left_out.len(), 1, "{left_out:?}");
    assert!(left_out[0].starts_with("effort"), "{left_out:?}");
    assert!(
        left_out.iter().all(|p| !p.contains("thinking")),
        "{left_out:?}"
    );
}
