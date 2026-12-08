//! D-060 (C001-T-107; C001-REQ-0453, C001-IF-012 §3): an `allow_large` Read is sized against the
//! context space remaining in the session (the effective compaction threshold minus the context
//! already used), not against the model's default threshold. Found by oracle run 48021133127,
//! C001-TS-04506.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use oxigent_it::mock_api::{MockApi, Response};
use serde_json::{Value, json};
use support::{against, run, temp_dir, text_response};

/// The SSE text of a response that calls `Read` with `input` and reports `input_tokens` of
/// context (the context already used when the call runs).
fn read_call_with_context(input_tokens: u64, input: &Value) -> String {
    let events = [
        json!({"type": "message_start", "message": {"id": "msg_r", "type": "message",
            "role": "assistant", "model": "claude-opus-5-5", "content": [], "stop_reason": null,
            "stop_sequence": null, "usage": {"input_tokens": input_tokens, "output_tokens": 1}}}),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "tool_use",
            "id": "toolu_r", "name": "Read", "input": {}}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta",
            "partial_json": input.to_string()}}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "message_delta", "delta": {"stop_reason": "tool_use", "stop_sequence": null},
            "usage": {"output_tokens": 20}}),
        json!({"type": "message_stop"}),
    ];
    events
        .iter()
        .map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap()))
        .collect()
}

/// The tool result of `toolu_r` in the second request.
fn read_result(api: &MockApi) -> Value {
    let requests = api.requests();
    requests[1].body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find_map(|m| {
            m["content"]
                .as_array()?
                .iter()
                .find(|c| c["type"] == "tool_result" && c["tool_use_id"] == "toolu_r")
                .cloned()
        })
        .expect("the Read result in request 2")
}

#[tokio::test]
async fn an_allow_large_read_above_the_remaining_context_is_refused_d_060() {
    let w = temp_dir("d060");
    // 40 000 bytes of text: an estimate of about 10 000 tokens (C001-REQ-0404), far below the
    // model's default threshold, above the 4 980 tokens left of the configured threshold.
    std::fs::write(w.join("big.txt"), "x".repeat(39_999) + "\n").unwrap();
    let api = MockApi::start().await.unwrap();
    // The first response reports 95 000 tokens of context; the threshold is set to 100 000.
    api.push(Response::sse(&read_call_with_context(
        95_000,
        &json!({"file_path": "big.txt", "allow_large": true}),
    )));
    api.push(Response::sse(&text_response("msg_end", "done")));
    let options = against(&api.base_url(), "d060")
        .cwd(&w)
        .tools(["Read"])
        .allowed_tools(["Read"])
        .compaction_threshold(100_000)
        .build()
        .unwrap();
    run("Read big.txt", options).await;
    let result = read_result(&api);
    let text = result["content"].to_string();
    let head: String = text.chars().take(300).collect();
    assert_eq!(result["is_error"], true, "not an error result: {head}");
    assert!(
        // 100 000 minus the context of the first response: 95 000 input and 20 output tokens.
        text.contains("above the 4980 tokens left in the context window"),
        "{head}"
    );
}
