//! C001-TC-026 (C001-T-028): `Client` turns against the mock Messages API server through the
//! base-URL option. A message sent while idle starts a turn; one sent during a turn joins the next
//! request; one sent during the final response starts the next turn; each result lists the
//! messages it answers; images are sent unchanged and invalid image data is refused before it
//! reaches the session. C001-TS-01021 to C001-TS-01025, C001-TS-01027 to C001-TS-01030,
//! C001-TS-01104 to C001-TS-01106. C001-TS-01101 is a compile-fail case in `tests/ui/`, run by the
//! trybuild driver of `facade.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use oxigent::{
    Client, Error, ImageMediaType, Message, MessageId, MessageStream, Options, ResultMessage,
    ToolOutput, UserInput, query,
};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::{Value, json};
use tokio::sync::Notify;

// --- Scripted responses ------------------------------------------------------------------------

fn sse(events: &[Value]) -> String {
    events
        .iter()
        .map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap()))
        .collect()
}

fn start(id: &str) -> Value {
    json!({"type": "message_start", "message": {"id": id, "type": "message", "role": "assistant",
        "model": "claude-opus-5-5", "content": [], "stop_reason": null, "stop_sequence": null,
        "usage": {"input_tokens": 10, "output_tokens": 1}}})
}

fn end(stop: &str) -> [Value; 2] {
    [
        json!({"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": null},
            "usage": {"output_tokens": 5}}),
        json!({"type": "message_stop"}),
    ]
}

/// A text response with stop reason `end_turn`, streamed in `parts` deltas.
fn text_response(id: &str, parts: &[&str]) -> String {
    let mut events = vec![
        start(id),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
    ];
    for part in parts {
        events.push(json!({"type": "content_block_delta", "index": 0,
            "delta": {"type": "text_delta", "text": part}}));
    }
    events.push(json!({"type": "content_block_stop", "index": 0}));
    events.extend(end("end_turn"));
    sse(&events)
}

/// A `slow_echo` call with stop reason `tool_use`.
fn slow_echo_call(id: &str, tool_use_id: &str, text: &str) -> String {
    let input = json!({"text": text}).to_string();
    let mut events = vec![
        start(id),
        json!({"type": "content_block_start", "index": 0, "content_block":
            {"type": "tool_use", "id": tool_use_id, "name": "slow_echo", "input": {}}}),
        json!({"type": "content_block_delta", "index": 0,
            "delta": {"type": "input_json_delta", "partial_json": input}}),
        json!({"type": "content_block_stop", "index": 0}),
    ];
    events.extend(end("tool_use"));
    sse(&events)
}

// --- Session helpers ---------------------------------------------------------------------------

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oxigent-turns-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

/// The `slow_echo` tool: signals `started`, waits `wait`, returns its text.
fn slow_echo(started: Arc<Notify>, wait: Duration) -> impl oxigent::Tool {
    oxigent::tool(
        "slow_echo",
        "Echo the text after a delay",
        json!({"type": "object", "properties": {"text": {"type": "string"}}}),
        move |input: Value, _ctx| {
            let started = Arc::clone(&started);
            async move {
                started.notify_one();
                tokio::time::sleep(wait).await;
                Ok(ToolOutput::text(input["text"].as_str().unwrap_or_default()))
            }
        },
    )
}

async fn connect(api: &MockApi, name: &str, tool: Option<Arc<Notify>>) -> (Client, MessageStream) {
    let mut builder = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(temp_dir(name))
        .api_key("sk-ant-test")
        .base_url(api.base_url())
        .env("ANTHROPIC_AUTH_TOKEN", "")
        .env("NO_PROXY", "*");
    if let Some(started) = tool {
        builder = builder
            .custom_tool(slow_echo(started, Duration::from_millis(500)))
            .allowed_tools(["slow_echo"]);
    }
    let (client, mut stream) = Client::connect(builder.build().expect("built"))
        .await
        .expect("connected");
    let init = stream.next().await.expect("init").expect("ok");
    assert!(matches!(
        init,
        Message::System(oxigent::SystemMessage::Init(_))
    ));
    (client, stream)
}

/// Every message up to and including the next result.
async fn until_result(stream: &mut MessageStream) -> (Vec<Message>, ResultMessage) {
    let mut seen = Vec::new();
    loop {
        let message = tokio::time::timeout(Duration::from_secs(10), stream.next())
            .await
            .expect("a message in time")
            .expect("stream open")
            .expect("ok");
        if let Message::Result(result) = &message {
            let result = result.clone();
            return (seen, result);
        }
        seen.push(message);
    }
}

/// The content of the last user message of a request, without cache breakpoints.
fn last_user_content(request: &RecordedRequest) -> Vec<Value> {
    let messages = request.body["messages"].as_array().expect("messages");
    let last = messages.last().expect("a message");
    assert_eq!(last["role"], "user");
    // The prompt-cache breakpoint on the last block is not part of what the user sent.
    let mut content = last["content"].as_array().expect("content").clone();
    for block in &mut content {
        if let Some(block) = block.as_object_mut() {
            block.remove("cache_control");
        }
    }
    content
}

fn texts(content: &[Value]) -> Vec<String> {
    content
        .iter()
        .filter(|b| b["type"] == "text")
        .map(|b| b["text"].as_str().unwrap().to_owned())
        .collect()
}

/// Waits until the mock server has received `n` requests.
async fn wait_requests(api: &MockApi, n: usize) {
    tokio::time::timeout(Duration::from_secs(10), async {
        while api.requests().len() < n {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("requests in time");
}

// --- Scenarios ---------------------------------------------------------------------------------

#[tokio::test]
async fn ts_01022_the_first_message_after_opening_starts_the_first_turn() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(&text_response("msg_1", &["First answer"])));
    let (client, mut stream) = connect(&api, "01022", None).await;
    client.send("First question").await.expect("sent");
    let (_, result) = until_result(&mut stream).await;
    assert_eq!(result.result.as_deref(), Some("First answer"));
    assert_eq!(
        texts(&last_user_content(&api.requests()[0])),
        ["First question"]
    );
}

#[tokio::test]
async fn ts_01021_a_follow_up_message_starts_turn_2() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(&text_response("msg_1", &["First answer"])));
    api.push(Response::sse(&text_response("msg_2", &["Second answer"])));
    let (client, mut stream) = connect(&api, "01021", None).await;
    client.send("First question").await.expect("sent");
    until_result(&mut stream).await;
    client.send("Second question").await.expect("sent");
    let (_, result) = until_result(&mut stream).await;
    assert_eq!(result.result.as_deref(), Some("Second answer"));
    let requests = api.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(texts(&last_user_content(&requests[1])), ["Second question"]);
}

#[tokio::test]
async fn ts_01023_and_01028_a_message_sent_during_a_tool_call_joins_request_2() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(&slow_echo_call("msg_1", "toolu_1", "A")));
    api.push(Response::sse(&text_response("msg_2", &["Checked both"])));
    let started = Arc::new(Notify::new());
    let (client, mut stream) = connect(&api, "01023", Some(Arc::clone(&started))).await;
    let u1 = UserInput::text("U1");
    let u1_id = u1.id();
    client.send(u1).await.expect("sent");
    started.notified().await;
    let u2_id = client
        .send("Also check B")
        .await
        .expect("sent during the call");
    assert_eq!(api.requests().len(), 1, "request 2 waits for the handler");
    let (seen, result) = until_result(&mut stream).await;
    assert!(seen.iter().all(|m| !matches!(m, Message::Result(_))));
    assert_eq!(result.result.as_deref(), Some("Checked both"));
    // C001-TS-01028: the result lists both messages.
    assert_eq!(result.user_message_uuids, [u1_id, u2_id]);
    let requests = api.requests();
    assert_eq!(requests.len(), 2);
    let content = last_user_content(&requests[1]);
    assert_eq!(content[0]["type"], "tool_result");
    assert_eq!(content[0]["tool_use_id"], "toolu_1");
    assert_eq!(content[1], json!({"type": "text", "text": "Also check B"}));
    // Exactly one result for the turn: nothing else is pending.
    client.close().await.expect("closed");
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn ts_01024_two_messages_sent_during_a_tool_call_keep_their_order() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(&slow_echo_call("msg_1", "toolu_1", "A")));
    api.push(Response::sse(&text_response("msg_2", &["Done"])));
    let started = Arc::new(Notify::new());
    let (client, mut stream) = connect(&api, "01024", Some(Arc::clone(&started))).await;
    client.send("Go").await.expect("sent");
    started.notified().await;
    let first = client.clone();
    tokio::spawn(async move { first.send("M1").await.expect("M1") })
        .await
        .expect("M1 task");
    let second = client.clone();
    tokio::spawn(async move { second.send("M2").await.expect("M2") })
        .await
        .expect("M2 task");
    until_result(&mut stream).await;
    let content = last_user_content(&api.requests()[1]);
    assert_eq!(texts(&content), ["M1", "M2"]);
}

#[tokio::test]
async fn ts_01025_a_message_sent_during_a_final_streamed_response_starts_turn_2() {
    let api = MockApi::start().await.expect("mock api");
    // Nine events, 40 ms apart: the response streams for about 300 ms.
    api.push(
        Response::sse(&text_response("msg_1", &["An", "s", "w", "er"]))
            .event_delay(Duration::from_millis(40)),
    );
    api.push(Response::sse(&text_response(
        "msg_2",
        &["Follow-up answer"],
    )));
    let (client, mut stream) = connect(&api, "01025", None).await;
    client.send("Question").await.expect("sent");
    wait_requests(&api, 1).await;
    let follow_up = UserInput::text("Follow-up");
    let follow_up_id = follow_up.id();
    client.send(follow_up).await.expect("sent while streaming");
    let (_, first) = until_result(&mut stream).await;
    assert_eq!(first.result.as_deref(), Some("Answer"));
    assert!(!first.user_message_uuids.contains(&follow_up_id));
    let (_, second) = until_result(&mut stream).await;
    assert_eq!(second.result.as_deref(), Some("Follow-up answer"));
    assert_eq!(second.user_message_uuids, [follow_up_id]);
    assert_eq!(texts(&last_user_content(&api.requests()[1])), ["Follow-up"]);
}

#[tokio::test]
async fn ts_01027_a_one_message_turn_lists_that_message() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(&text_response("msg_1", &["Hello"])));
    let (client, mut stream) = connect(&api, "01027", None).await;
    let id: MessageId = "11111111-1111-4111-8111-111111111111"
        .parse()
        .expect("uuid");
    client
        .send(UserInput::text("Hi").with_id(id))
        .await
        .expect("sent");
    let (_, result) = until_result(&mut stream).await;
    assert_eq!(result.user_message_uuids, [id]);
}

#[tokio::test]
async fn ts_01029_a_one_shot_query_lists_its_prompt_message() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(&text_response("msg_1", &["Ok"])));
    let prompt = UserInput::text("Hello");
    let id = prompt.id();
    let options = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(temp_dir("01029"))
        .api_key("sk-ant-test")
        .base_url(api.base_url())
        .env("NO_PROXY", "*")
        .build()
        .expect("built");
    let items: Vec<_> = query(prompt, options).collect().await;
    let Some(Ok(Message::Result(result))) = items.last() else {
        panic!("a result last: {items:?}");
    };
    assert_eq!(result.user_message_uuids, [id]);
}

#[tokio::test]
async fn ts_01030_an_image_is_sent_as_an_image_block() {
    let cases = [
        (ImageMediaType::Png, "image/png", "iVBORw0KGgoAAAAN"),
        (ImageMediaType::Jpeg, "image/jpeg", "/9j/4AAQSkZJRgAB"),
        (ImageMediaType::Gif, "image/gif", "R0lGODlhAQABAIAA"),
        (ImageMediaType::Webp, "image/webp", "UklGRiQAAABXRUJQ"),
    ];
    for (media_type, wire, data) in cases {
        let api = MockApi::start().await.expect("mock api");
        api.push(Response::sse(&text_response("msg_1", &["A picture"])));
        let (client, mut stream) = connect(&api, "01030", None).await;
        client
            .send(UserInput::text("Describe this").with_image(media_type, data))
            .await
            .expect("sent");
        until_result(&mut stream).await;
        let content = last_user_content(&api.requests()[0]);
        assert_eq!(content[0], json!({"type": "text", "text": "Describe this"}));
        assert_eq!(
            content[1],
            json!({"type": "image", "source": {"type": "base64", "media_type": wire, "data": data}})
        );
    }
}

#[tokio::test]
async fn ts_01104_a_client_message_with_invalid_image_data_is_rejected() {
    for data in ["", "iVBOR*w0KGgo!", "iVBOR-w0KGgo_AAA"] {
        let api = MockApi::start().await.expect("mock api");
        api.push(Response::sse(&text_response("msg_1", &["Answer 1"])));
        api.push(Response::sse(&text_response("msg_2", &["Answer 2"])));
        let (client, mut stream) = connect(&api, "01104", None).await;
        client.send("Question 1").await.expect("sent");
        until_result(&mut stream).await;
        let error = client
            .send(UserInput::text("Describe this").with_image(ImageMediaType::Png, data))
            .await
            .expect_err("invalid image data");
        assert!(matches!(error, Error::InvalidInput { .. }), "{error:?}");
        assert_eq!(error.code(), "ERR-INP-001");
        assert_eq!(api.requests().len(), 1, "no request for that message");
        client.send("Question 2").await.expect("sent");
        let (seen, _) = until_result(&mut stream).await;
        assert!(
            seen.iter()
                .all(|m| !format!("{m:?}").contains("Describe this"))
        );
        let body = api.requests()[1].body.to_string();
        assert!(body.contains("Question 1") && body.contains("Question 2"));
        assert!(!body.contains("Describe this"), "{body}");
    }
}

#[tokio::test]
async fn ts_01105_a_query_prompt_with_an_empty_image_starts_no_turn() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(&text_response("msg_1", &["Ok"])));
    let options = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(temp_dir("01105"))
        .api_key("sk-ant-test")
        .base_url(api.base_url())
        .env("NO_PROXY", "*")
        .build()
        .expect("built");
    let prompt = UserInput::text("Describe this").with_image(ImageMediaType::Jpeg, "");
    let items: Vec<_> = query(prompt, options).collect().await;
    assert_eq!(items.len(), 1);
    assert!(matches!(items[0], Err(Error::InvalidInput { .. })));
    assert!(api.requests().is_empty());
}

#[tokio::test]
async fn ts_01106_valid_padded_base64_data_is_accepted() {
    let data = "R0lGODlhAQABAIAAAP8AAP8AACH5BAAAAAAALAAAAAABAAEAAAICRAEAOw==";
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(&text_response("msg_1", &["A pixel"])));
    let (client, mut stream) = connect(&api, "01106", None).await;
    client
        .send(UserInput::text("x").with_image(ImageMediaType::Gif, data))
        .await
        .expect("no invalid-input error");
    until_result(&mut stream).await;
    let content = last_user_content(&api.requests()[0]);
    assert_eq!(content[1]["source"]["data"], data);
}
