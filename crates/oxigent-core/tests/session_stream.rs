//! C001-TC-017 (C001-T-019): the session task's ordered stream with the mocked model client.
//! C001-TS-01001 (one-shot query: init, assistant, result), C001-TS-01002 (two turns of a Client
//! session on one stream), C001-TS-01037 (init before the first user message), C001-TS-01039
//! (two concurrent sessions keep their identities apart). C001-T-023 and C001-T-029 extend this
//! file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::session::init::InitFacts;
use oxigent_core::session::{MessageStream, SessionSpec, start_client, start_query};
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::policy::RetryPolicy;
use oxigent_model::seam::ModelFailure;
use oxigent_model::table::ModelTable;
use oxigent_protocol::{
    AssistantErrorCategory, ContentBlock, CredentialSource, Message, PermissionMode, ResultSubtype,
    SessionId, StopReason, SystemMessage, TerminalReason,
};
use serde_json::json;

fn spec() -> SessionSpec {
    SessionSpec {
        session_id: SessionId::new_random(),
        init: InitFacts {
            cwd: "/proj".into(),
            model: "claude-opus-5-5".into(),
            permission_mode: PermissionMode::Default,
            tools: vec!["Read".into(), "echo".into()],
            credential_source: CredentialSource::EnvApiKey,
        },
        system_prompt: "You are oxigent.".into(),
        thinking: None,
        effort: None,
        retry: RetryPolicy::default()
            .with_backoff(Duration::from_millis(1), Duration::from_millis(1)),
        diagnostics: Diagnostics::disabled(),
        table: ModelTable::release().expect("table"),
    }
}

fn prompt(text: &str) -> Vec<serde_json::Value> {
    vec![json!({"type": "text", "text": text})]
}

async fn collect(stream: MessageStream) -> Vec<Message> {
    stream.collect().await
}

fn assistant_text(message: &Message) -> Option<String> {
    match message {
        Message::Assistant(a) => a.message.content.iter().find_map(|b| match b {
            ContentBlock::Text { text } => Some(text.clone()),
            _ => None,
        }),
        _ => None,
    }
}

#[tokio::test]
async fn ts_01001_one_shot_query_yields_init_assistant_and_result_in_order() {
    let mock = MockModelClient::new();
    mock.push(Turn::text("claude-opus-5-5", "Hello"));
    let spec = spec();
    let session = spec.session_id;
    let messages = collect(start_query(
        spec,
        Arc::new(mock.clone()),
        prompt("Say hello"),
    ))
    .await;
    assert_eq!(messages.len(), 3, "{messages:#?}");
    let Message::System(SystemMessage::Init(init)) = &messages[0] else {
        panic!("message 1 is the init message: {:?}", messages[0]);
    };
    assert_eq!(init.session_id, session);
    assert_eq!(init.cwd, "/proj");
    assert_eq!(init.model, "claude-opus-5-5");
    assert_eq!(init.tools, ["Read", "echo"]);
    assert_eq!(init.credential_source, CredentialSource::EnvApiKey);
    assert_eq!(assistant_text(&messages[1]).as_deref(), Some("Hello"));
    let Message::Result(result) = &messages[2] else {
        panic!("message 3 is the result");
    };
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert!(!result.is_error);
    assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
    assert_eq!(result.stop_reason, Some(StopReason::EndTurn));
    assert_eq!(result.result.as_deref(), Some("Hello"));
    assert_eq!(result.num_turns, 1);
    assert_eq!(result.usage.output_tokens, 5);
    assert!(result.total_cost_usd > 0.0);
    assert_eq!(result.user_message_uuids.len(), 1);
    let request = &mock.requests()[0];
    assert_eq!(
        request.body["messages"][0]["content"][0]["text"],
        "Say hello"
    );
    assert_eq!(request.body["system"][0]["text"], "You are oxigent.");
}

#[tokio::test]
async fn ts_01037_client_session_emits_init_before_its_first_turn() {
    let mock = MockModelClient::new();
    let (handle, mut stream) = start_client(spec(), Arc::new(mock.clone()));
    let first = tokio::time::timeout(Duration::from_secs(5), stream.next())
        .await
        .expect("init arrives without a user message")
        .expect("item");
    assert!(matches!(first, Message::System(SystemMessage::Init(_))));
    assert!(
        mock.requests().is_empty(),
        "no request before a user message"
    );
    handle.close().await;
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn ts_01002_client_session_delivers_two_turns_on_the_same_stream() {
    let mock = MockModelClient::new();
    mock.push(Turn::text("claude-opus-5-5", "Answer 1"));
    mock.push(Turn::text("claude-opus-5-5", "Answer 2"));
    let (handle, mut stream) = start_client(spec(), Arc::new(mock.clone()));
    assert!(matches!(
        stream.next().await,
        Some(Message::System(SystemMessage::Init(_)))
    ));
    let first_id = handle.send("Question 1").await.expect("sent");
    assert_eq!(
        assistant_text(&stream.next().await.expect("assistant 1")).as_deref(),
        Some("Answer 1")
    );
    let Some(Message::Result(first)) = stream.next().await else {
        panic!("result 1")
    };
    assert_eq!(first.user_message_uuids, [first_id]);

    let second_id = handle.send("Question 2").await.expect("sent");
    assert_eq!(
        assistant_text(&stream.next().await.expect("assistant 2")).as_deref(),
        Some("Answer 2")
    );
    let Some(Message::Result(second)) = stream.next().await else {
        panic!("result 2")
    };
    assert_eq!(second.result.as_deref(), Some("Answer 2"));
    assert_eq!(second.user_message_uuids, [second_id]);
    assert_ne!(first.uuid, second.uuid);

    // The second request carries the whole conversation.
    let request = &mock.requests()[1];
    let roles: Vec<&str> = request.body["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .map(|m| m["role"].as_str().unwrap())
        .collect();
    assert_eq!(roles, ["user", "assistant", "user"]);
    handle.close().await;
    assert!(stream.next().await.is_none());
    assert!(handle.send("after close").await.is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ts_01039_two_concurrent_queries_keep_their_identities_apart() {
    let (a, b) = (MockModelClient::new(), MockModelClient::new());
    a.push(Turn::text("claude-opus-5-5", "from a").header_delay(Duration::from_millis(20)));
    b.push(Turn::text("claude-opus-5-5", "from b"));
    let (first, second) = tokio::join!(
        collect(start_query(spec(), Arc::new(a), prompt("a"))),
        collect(start_query(spec(), Arc::new(b), prompt("b"))),
    );
    let session_of = |messages: &[Message]| match &messages[0] {
        Message::System(SystemMessage::Init(init)) => init.session_id,
        other => panic!("init first: {other:?}"),
    };
    let (sa, sb) = (session_of(&first), session_of(&second));
    assert_ne!(sa, sb);
    for (messages, session) in [(&first, sa), (&second, sb)] {
        assert_eq!(messages.len(), 3);
        for message in messages.iter() {
            assert_eq!(message.session_id(), Some(session), "{message:?}");
        }
    }
    assert_eq!(assistant_text(&first[1]).as_deref(), Some("from a"));
    assert_eq!(assistant_text(&second[1]).as_deref(), Some("from b"));
}

#[tokio::test]
async fn session_a_failed_request_ends_with_an_assistant_error_and_an_api_error_result() {
    let mock = MockModelClient::new();
    mock.push(Turn::failure(ModelFailure::Status {
        status: 500,
        retry_after: None,
        error_type: Some("api_error".into()),
        message: "boom".into(),
    }));
    mock.push(Turn::failure(ModelFailure::Status {
        status: 401,
        retry_after: None,
        error_type: Some("authentication_error".into()),
        message: "invalid x-api-key".into(),
    }));
    let messages = collect(start_query(spec(), Arc::new(mock), prompt("hi"))).await;
    let kinds: Vec<&str> = messages
        .iter()
        .map(|m| match m {
            Message::System(SystemMessage::Init(_)) => "init",
            Message::System(SystemMessage::ApiRetry(_)) => "retry",
            Message::Assistant(_) => "assistant",
            Message::Result(_) => "result",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds, ["init", "retry", "assistant", "result"]);
    let Message::Assistant(error) = &messages[2] else {
        unreachable!()
    };
    assert_eq!(
        error.error,
        Some(AssistantErrorCategory::AuthenticationFailed)
    );
    let Message::Result(result) = &messages[3] else {
        unreachable!()
    };
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert!(result.is_error);
    assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
    assert_eq!(result.api_error_status, Some(401));
}

#[tokio::test]
async fn session_dropping_the_stream_ends_the_session_task() {
    let mock = MockModelClient::new();
    let (handle, stream) = start_client(spec(), Arc::new(mock));
    drop(stream);
    // The init send fails, the task ends, and the handle reports the session closed.
    let closed = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if handle.send("x").await.is_err() {
                break;
            }
        }
    })
    .await;
    assert!(closed.is_ok());
}
