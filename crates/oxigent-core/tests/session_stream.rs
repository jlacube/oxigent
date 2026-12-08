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
use oxigent_core::permission::gate::AllowAll;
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
            withheld_keys: Vec::new(),
        },
        system_prompt: "You are oxigent.".into(),
        system_prompt_digest: "0000000000000000".into(),
        project_context: None,
        context_loader: None,
        compaction_threshold: None,
        context_remaining: None,
        prompt_rebuild: None,
        thinking: None,
        effort: None,
        retry: RetryPolicy::default()
            .with_backoff(Duration::from_millis(1), Duration::from_millis(1)),
        diagnostics: Diagnostics::disabled(),
        table: ModelTable::release().expect("table"),
        tool_definitions: Vec::new(),
        tools: Vec::new(),
        gate: Arc::new(AllowAll),
        partial_messages: false,
        fallback_models: Vec::new(),
        limits: Default::default(),
        turn_start: None,
        spill: None,
        secondary: None,
        transcript: None,
        session_lock: None,
        resumed: None,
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

// -------------------------------------------------------------------------------------------
// C001-T-023 extension of C001-TC-017: tool rounds, stop reasons, failed requests.
// -------------------------------------------------------------------------------------------

mod common;

#[tokio::test]
async fn ts_01038_messages_of_a_three_round_session_are_identified() {
    let echo = common::Echo::new("echo");
    let mock = MockModelClient::new();
    for i in 1..=3 {
        mock.push(common::response(
            &format!("msg_{i}"),
            &[common::echo_call(&format!("t{i}"), json!({"text": "x"}))],
            "tool_use",
        ));
    }
    mock.push(common::response(
        "msg_4",
        &[common::text("done")],
        "end_turn",
    ));
    let messages = collect(start_query(
        common::spec_with(&[echo]),
        Arc::new(mock),
        prompt("go"),
    ))
    .await;
    let Message::System(SystemMessage::Init(init)) = &messages[0] else {
        panic!("init first")
    };
    let mut ids = std::collections::HashSet::new();
    for message in &messages {
        assert_eq!(message.session_id(), Some(init.session_id), "{message:?}");
        let id = message.uuid().expect("every message has an ID");
        assert!(id.to_string().parse::<uuid_check::Uuid>().is_ok());
        assert!(ids.insert(id), "message IDs are unique");
    }
    assert!(
        messages.len() > 4 + 3 + 1,
        "init, 4 assistants, 3 tool-result users, result"
    );
}

/// A minimal UUID text check (8-4-4-4-12 hexadecimal), so the test needs no UUID crate.
mod uuid_check {
    pub struct Uuid;
    impl std::str::FromStr for Uuid {
        type Err = ();
        fn from_str(s: &str) -> Result<Self, ()> {
            let groups: Vec<&str> = s.split('-').collect();
            let lengths: Vec<usize> = groups.iter().map(|g| g.len()).collect();
            if lengths == [8, 4, 4, 4, 12]
                && groups
                    .iter()
                    .all(|g| g.chars().all(|c| c.is_ascii_hexdigit()))
            {
                Ok(Uuid)
            } else {
                Err(())
            }
        }
    }
}

#[tokio::test]
async fn ts_01049_three_turns_give_three_result_messages() {
    let echo = common::Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(common::response(
        "m1",
        &[common::text("turn 1")],
        "end_turn",
    ));
    mock.push(common::response(
        "m2",
        &[common::echo_call("a", json!({"text": "1"}))],
        "tool_use",
    ));
    mock.push(common::response(
        "m3",
        &[common::echo_call("b", json!({"text": "2"}))],
        "tool_use",
    ));
    mock.push(common::response(
        "m4",
        &[common::text("turn 2")],
        "end_turn",
    ));
    mock.push(common::response(
        "m5",
        &[common::text("odd")],
        "future_reason",
    ));
    let (handle, mut stream) = start_client(common::spec_with(&[echo]), Arc::new(mock));
    let mut all = vec![stream.next().await.expect("init")];
    for question in ["one", "two", "three"] {
        handle.send(question).await.expect("sent");
        loop {
            let message = stream.next().await.expect("message");
            let is_result = matches!(message, Message::Result(_));
            all.push(message);
            if is_result {
                break;
            }
        }
    }
    handle.close().await;
    assert!(stream.next().await.is_none());
    let results: Vec<usize> = all
        .iter()
        .enumerate()
        .filter(|(_, m)| matches!(m, Message::Result(_)))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(results.len(), 3);
    assert_eq!(
        *results.last().unwrap(),
        all.len() - 1,
        "the last result ends the stream's last turn"
    );
    let Message::Result(third) = &all[results[2]] else {
        unreachable!()
    };
    assert_eq!(third.subtype, ResultSubtype::ErrorDuringExecution);
}

#[tokio::test]
async fn ts_01102_a_turn_ended_by_a_failure_reports_its_http_status() {
    let cases: [(ModelFailure, Option<u16>); 3] = [
        (
            ModelFailure::Status {
                status: 400,
                retry_after: None,
                error_type: Some("invalid_request_error".into()),
                message: "bad".into(),
            },
            Some(400),
        ),
        (
            ModelFailure::Status {
                status: 401,
                retry_after: None,
                error_type: Some("authentication_error".into()),
                message: "key".into(),
            },
            Some(401),
        ),
        (
            ModelFailure::Connection {
                message: "connection refused".into(),
            },
            None,
        ),
    ];
    for (failure, status) in cases {
        let mock = MockModelClient::new();
        // A connection failure is retried; it fails every attempt (1 + 10 retries).
        for _ in 0..11 {
            mock.push(Turn::failure(failure.clone()));
        }
        let messages = collect(start_query(spec(), Arc::new(mock), prompt("Hi"))).await;
        let Some(Message::Result(result)) = messages.last() else {
            panic!("result last")
        };
        assert_eq!(
            result.terminal_reason,
            Some(TerminalReason::ApiError),
            "{failure:?}"
        );
        assert!(result.is_error);
        assert_eq!(result.api_error_status, status, "{failure:?}");
    }
}

// -------------------------------------------------------------------------------------------
// C001-T-029 extension of C001-TC-017: result subtypes, terminal reasons and fields with limits,
// budget and usage. The interrupt rows of C001-TS-01054 and C001-TS-01056 run in C001-TC-028
// (C001-T-030), the key-helper row of C001-TS-01054 in C001-TC-049 (C001-T-050).
// -------------------------------------------------------------------------------------------

mod limit_cases {
    use super::*;
    use oxigent_core::session::limits::Limits;
    use oxigent_core::session::start_query_with_id;
    use oxigent_protocol::{MessageId, ResultMessage};

    /// The scripted cases of C001-TS-01005, C001-TS-01053, C001-TS-01054 and C001-TS-01056.
    #[derive(Debug, Clone, Copy)]
    enum Case {
        /// Response 1 text "Done" with stop "end_turn".
        Completed,
        /// Max-turns 1 and response 1 an "echo" call.
        MaxTurns,
        /// Budget 0.01 USD and response 1 an "echo" call costing 0.012 USD.
        Budget,
        /// Response 1 with stop reason "future_reason".
        FutureReason,
        /// HTTP 400 for request 1.
        Http400,
    }

    async fn run(case: Case) -> Vec<Message> {
        let echo = common::Echo::new("echo");
        let mut spec = common::spec_with(std::slice::from_ref(&echo));
        let mock = MockModelClient::new();
        let call = [common::echo_call("t1", json!({"text": "x"}))];
        match case {
            Case::Completed => {
                mock.push(common::response(
                    "msg_1",
                    &[common::text("Done")],
                    "end_turn",
                ));
            }
            Case::MaxTurns => {
                spec.limits = Limits {
                    max_turns: Some(1),
                    max_budget_usd: None,
                };
                mock.push(common::response("msg_1", &call, "tool_use"));
            }
            Case::Budget => {
                spec.limits = Limits {
                    max_turns: None,
                    max_budget_usd: Some(0.01),
                };
                mock.push(common::costing("msg_1", &call, "tool_use", 0.012));
            }
            Case::FutureReason => {
                mock.push(common::response(
                    "msg_1",
                    &[common::text("Hmm")],
                    "future_reason",
                ));
            }
            Case::Http400 => {
                mock.push(Turn::failure(ModelFailure::Status {
                    status: 400,
                    retry_after: None,
                    error_type: Some("invalid_request_error".into()),
                    message: "bad".into(),
                }));
            }
        }
        collect(start_query(spec, Arc::new(mock), prompt("Go"))).await
    }

    async fn result(case: Case) -> ResultMessage {
        common::result_of(&run(case).await).clone()
    }

    #[tokio::test]
    async fn ts_01005_the_stream_ends_without_an_error_item_after_its_result() {
        let rows = [
            (Case::Completed, ResultSubtype::Success, false),
            (Case::MaxTurns, ResultSubtype::ErrorMaxTurns, true),
            (
                Case::FutureReason,
                ResultSubtype::ErrorDuringExecution,
                true,
            ),
        ];
        for (case, subtype, is_error) in rows {
            let messages = run(case).await;
            // The core stream carries messages only: the last item is the result.
            let Some(Message::Result(result)) = messages.last() else {
                panic!("{case:?}: a result last")
            };
            assert_eq!(result.subtype, subtype, "{case:?}");
            assert_eq!(result.is_error, is_error, "{case:?}");
        }
    }

    #[tokio::test]
    async fn ts_01051_a_successful_two_request_turn_reports_its_fields() {
        let echo = common::Echo::new("echo");
        let spec = common::spec_with(std::slice::from_ref(&echo));
        let session_id = spec.session_id;
        let mock = MockModelClient::new();
        mock.push(common::response_usage(
            "msg_1",
            &[common::echo_call("t1", json!({"text": "x"}))],
            "tool_use",
            json!({"input_tokens": 100, "output_tokens": 1, "cache_read_input_tokens": 0,
                "cache_creation_input_tokens": 50}),
            json!({"output_tokens": 20}),
        ));
        mock.push(common::response_usage(
            "msg_2",
            &[common::text("Done.")],
            "end_turn",
            json!({"input_tokens": 150, "output_tokens": 1, "cache_read_input_tokens": 50,
                "cache_creation_input_tokens": 0}),
            json!({"output_tokens": 30}),
        ));
        let id = MessageId::new_random();
        let messages = collect(start_query_with_id(
            spec,
            Arc::new(mock),
            prompt("Echo then finish"),
            id,
        ))
        .await;
        let result = common::result_of(&messages);
        assert_eq!(result.subtype, ResultSubtype::Success);
        assert!(!result.is_error);
        assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
        assert_eq!(result.stop_reason, Some(StopReason::EndTurn));
        assert_eq!(result.result.as_deref(), Some("Done."));
        assert_eq!(result.num_turns, 2);
        assert!(result.duration_ms >= result.duration_api_ms);
        let u = &result.usage;
        assert_eq!(
            (
                u.input_tokens,
                u.output_tokens,
                u.cache_read_input_tokens,
                u.cache_creation_input_tokens
            ),
            (250, 50, 50, 50)
        );
        assert!(result.model_usage.contains_key("claude-opus-5-5"));
        assert!(result.total_cost_usd > 0.0);
        assert!(result.permission_denials.is_empty());
        assert_eq!(result.session_id, session_id);
        assert_eq!(result.user_message_uuids, [id]);
    }

    #[tokio::test]
    async fn ts_01052_an_error_result_carries_an_errors_list_instead_of_a_result_text() {
        let result = result(Case::MaxTurns).await;
        assert_eq!(result.subtype, ResultSubtype::ErrorMaxTurns);
        assert!(!result.errors.is_empty());
        assert!(result.result.is_none());
    }

    #[tokio::test]
    async fn ts_01053_each_case_yields_its_subtype() {
        let rows = [
            (Case::Completed, ResultSubtype::Success),
            (Case::MaxTurns, ResultSubtype::ErrorMaxTurns),
            (Case::Budget, ResultSubtype::ErrorMaxBudgetUsd),
            (Case::FutureReason, ResultSubtype::ErrorDuringExecution),
        ];
        for (case, subtype) in rows {
            assert_eq!(result(case).await.subtype, subtype, "{case:?}");
        }
    }

    #[tokio::test]
    async fn ts_01054_each_trigger_yields_its_terminal_reason() {
        let rows = [
            (Case::Completed, TerminalReason::Completed),
            (Case::MaxTurns, TerminalReason::MaxTurns),
            (Case::Budget, TerminalReason::BudgetExhausted),
            (Case::Http400, TerminalReason::ApiError),
        ];
        for (case, reason) in rows {
            assert_eq!(result(case).await.terminal_reason, Some(reason), "{case:?}");
        }
    }

    #[tokio::test]
    async fn ts_01056_subtype_and_terminal_reason_give_is_error() {
        let rows = [
            (
                Case::Completed,
                ResultSubtype::Success,
                TerminalReason::Completed,
                false,
            ),
            (
                Case::Http400,
                ResultSubtype::Success,
                TerminalReason::ApiError,
                true,
            ),
            (
                Case::MaxTurns,
                ResultSubtype::ErrorMaxTurns,
                TerminalReason::MaxTurns,
                true,
            ),
            (
                Case::Budget,
                ResultSubtype::ErrorMaxBudgetUsd,
                TerminalReason::BudgetExhausted,
                true,
            ),
        ];
        for (case, subtype, reason, is_error) in rows {
            let result = result(case).await;
            assert_eq!(result.subtype, subtype, "{case:?}");
            assert_eq!(result.terminal_reason, Some(reason), "{case:?}");
            assert_eq!(result.is_error, is_error, "{case:?}");
        }
    }
}
