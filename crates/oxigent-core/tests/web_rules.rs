//! C001-T-044: WebFetch and WebSearch under the user-initiated rule (C001-REQ-0602 to
//! C001-REQ-0605). Scenarios C001-TS-0603 to C001-TS-0607 and C001-TS-0610 to C001-TS-0614, with
//! stub web tools under the built-in names that count their requests in place of the page server,
//! the recording proxy and the mock server's search requests (`60-test-plan.md` §8 rule 3): the
//! engine decides before dispatch runs a tool, so a stub that never runs proves that no request
//! left. C001-T-119 adds C001-TS-0608 and C001-TS-0609; C001-TS-0615 runs in C001-T-096.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use common::{
    Echo, call, collect, prompt, response, result_text, results_of_request, spec_with, text,
};
use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::gate::{CallbackDecision, CallbackRequest, GateCallback};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::permission::web::domain_matches;
use oxigent_core::session::start_query;
use oxigent_model::mock::MockModelClient;
use oxigent_protocol::{PermissionMode, RuleBehavior};
use serde_json::{Value, json};
use tokio::sync::Notify;

fn cwd() -> PathBuf {
    std::env::temp_dir()
}

fn engine(
    rules: &[(RuleBehavior, &str)],
    mode: PermissionMode,
    callback: Option<GateCallback>,
) -> PermissionEngine {
    let mut set = RuleSet::new();
    for (behavior, text) in rules {
        set.add_text(Layer::Options, *behavior, text, &Diagnostics::disabled())
            .unwrap();
    }
    let cwd = cwd();
    PermissionEngine::new(EngineConfig {
        rules: set,
        dirs: WorkingDirs::new(DirForms::of(&cwd, &cwd)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(mode, false)),
        cwd,
        home: None,
        shell_home: None,
        callback,
        diagnostics: Diagnostics::disabled(),
    })
}

fn fetch(url: &str) -> Value {
    json!({"url": url, "prompt": "Summarise"})
}

/// Runs one response of `calls` with the stub tools and returns the requests of the mock.
async fn run(tools: &[Echo], gate: PermissionEngine, calls: &[Value]) -> Arc<MockModelClient> {
    let mock = MockModelClient::new();
    mock.push(response("msg_1", calls, "tool_use"));
    mock.push(response("msg_2", &[text("done")], "end_turn"));
    let mock = Arc::new(mock);
    let mut spec = spec_with(tools);
    spec.gate = Arc::new(gate);
    collect(start_query(spec, mock.clone(), prompt("Go"))).await;
    mock
}

/// Each callback invocation: tool name, input, and the stub's request count at that time.
type AskLog = Arc<Mutex<Vec<(String, Value, usize)>>>;

/// A callback that records each tool name and input, with the stub's request count at that time,
/// and answers `answer(request)`.
fn recording(
    stub: &Echo,
    answer: impl Fn(&CallbackRequest) -> CallbackDecision + Send + Sync + 'static,
) -> (GateCallback, AskLog) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let (seen, stub) = (Arc::clone(&log), stub.clone());
    let callback: GateCallback = Arc::new(move |request: CallbackRequest| {
        seen.lock().unwrap().push((
            request.call.tool_name.clone(),
            request.call.input.clone(),
            stub.calls(),
        ));
        let decision = answer(&request);
        Box::pin(async move { Ok(decision) })
    });
    (callback, log)
}

fn allow_all(_: &CallbackRequest) -> CallbackDecision {
    CallbackDecision::Allow {
        updated_input: None,
        updates: Vec::new(),
    }
}

fn deny_all(_: &CallbackRequest) -> CallbackDecision {
    CallbackDecision::Deny {
        message: "not now".into(),
        interrupt: false,
    }
}

#[tokio::test]
async fn web_nothing_is_fetched_while_pending_or_after_a_denial_ts_0603() {
    let page = Echo::new("WebFetch");
    let (asked, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let (a, r) = (Arc::clone(&asked), Arc::clone(&release));
    let callback: GateCallback = Arc::new(move |_| {
        let (a, r) = (Arc::clone(&a), Arc::clone(&r));
        Box::pin(async move {
            a.notify_one();
            r.notified().await;
            Ok(CallbackDecision::Deny {
                message: "denied by the user".into(),
                interrupt: false,
            })
        })
    });
    let gate = engine(&[], PermissionMode::Default, Some(callback));
    let stub = page.clone();
    let running = tokio::spawn(async move {
        run(
            std::slice::from_ref(&stub),
            gate,
            &[call(
                "t1",
                "WebFetch",
                fetch("http://docs.example.test/page"),
            )],
        )
        .await
    });
    asked.notified().await;
    assert_eq!(page.calls(), 0, "0 requests while the callback waits");
    release.notify_one();
    let mock = running.await.unwrap();
    let result = &results_of_request(&mock, 1)[0];
    assert_eq!(result["is_error"], true);
    assert!(result_text(result).contains("denied by the user"));
    assert_eq!(page.calls(), 0, "0 requests after the denial");
}

#[tokio::test]
async fn web_a_denied_web_search_sends_no_request_ts_0604() {
    let search = Echo::new("WebSearch");
    let mock = run(
        std::slice::from_ref(&search),
        engine(
            &[(RuleBehavior::Deny, "WebSearch")],
            PermissionMode::Default,
            None,
        ),
        &[call(
            "t1",
            "WebSearch",
            json!({"query": "rust async runtime"}),
        )],
    )
    .await;
    let result = &results_of_request(&mock, 1)[0];
    assert_eq!(result["is_error"], true);
    assert!(result_text(result).contains("denied by the rule WebSearch"));
    assert_eq!(search.calls(), 0, "no search request");
    assert_eq!(mock.requests().len(), 2, "agent-loop requests only");
}

#[tokio::test]
async fn web_one_allowed_one_denied_in_one_response_ts_0605() {
    let page = Echo::new("WebFetch");
    let (callback, _) = recording(&page, |r| {
        if r.call.input["url"] == "http://docs.example.test/a" {
            allow_all(r)
        } else {
            deny_all(r)
        }
    });
    let gate = engine(&[], PermissionMode::Default, Some(callback));
    let mock = run(
        std::slice::from_ref(&page),
        gate,
        &[
            call("ta", "WebFetch", fetch("http://docs.example.test/a")),
            call("tb", "WebFetch", fetch("http://docs.example.test/b")),
        ],
    )
    .await;
    let fetched = page.inputs.lock().unwrap().clone();
    assert_eq!(fetched.len(), 1, "exactly one request");
    assert_eq!(fetched[0]["url"], "http://docs.example.test/a");
    let results = results_of_request(&mock, 1);
    assert_eq!(results[1]["tool_use_id"], "tb");
    assert_eq!(results[1]["is_error"], true);
}

#[tokio::test]
async fn web_the_callback_is_asked_in_default_and_accept_edits_ts_0606() {
    let rows = [
        (
            PermissionMode::Default,
            "WebFetch",
            fetch("http://docs.example.test/page"),
        ),
        (
            PermissionMode::Default,
            "WebSearch",
            json!({"query": "rust async runtime"}),
        ),
        (
            PermissionMode::AcceptEdits,
            "WebFetch",
            fetch("http://docs.example.test/page"),
        ),
        (
            PermissionMode::AcceptEdits,
            "WebSearch",
            json!({"query": "rust async runtime"}),
        ),
    ];
    for (mode, tool, input) in rows {
        let stub = Echo::new(tool);
        let (callback, log) = recording(&stub, allow_all);
        run(
            std::slice::from_ref(&stub),
            engine(&[], mode.clone(), Some(callback)),
            &[call("t1", tool, input.clone())],
        )
        .await;
        let log = log.lock().unwrap().clone();
        assert_eq!(log.len(), 1, "{mode:?} {tool}: invoked once");
        assert_eq!(log[0].0, tool);
        assert_eq!(log[0].1, input);
        assert_eq!(log[0].2, 0, "{mode:?} {tool}: asked before any request");
        assert_eq!(stub.calls(), 1, "allowed: it runs afterwards");
    }
}

#[tokio::test]
async fn web_with_no_callback_an_unresolved_call_is_denied_ts_0607_ts_0610() {
    for url in [
        "http://docs.example.test/page",
        "https://docs.rs/serde",
        "https://developer.mozilla.org/en-US/",
        "https://docs.anthropic.com/",
    ] {
        let page = Echo::new("WebFetch");
        let mock = run(
            std::slice::from_ref(&page),
            engine(&[], PermissionMode::Default, None),
            &[call("t1", "WebFetch", fetch(url))],
        )
        .await;
        let result = &results_of_request(&mock, 1)[0];
        assert_eq!(result["is_error"], true, "{url}");
        assert!(result_text(result).contains("Permission denied"), "{url}");
        assert_eq!(page.calls(), 0, "{url}: no built-in allow list");
    }
}

/// Runs one WebFetch of `url` under the allow rule `rule` with a deny-all callback; returns
/// (callback invocations, page requests).
async fn under_allow_rule(rule: &str, url: &str) -> (usize, usize) {
    let page = Echo::new("WebFetch");
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let callback: GateCallback = Arc::new(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
        Box::pin(async {
            Ok(CallbackDecision::Deny {
                message: "no".into(),
                interrupt: false,
            })
        })
    });
    run(
        std::slice::from_ref(&page),
        engine(
            &[(RuleBehavior::Allow, rule)],
            PermissionMode::Default,
            Some(callback),
        ),
        &[call("t1", "WebFetch", fetch(url))],
    )
    .await;
    (asked.load(Ordering::SeqCst), page.calls())
}

#[tokio::test]
async fn web_exact_domain_rules_ts_0611_ts_0612() {
    let rule = "WebFetch(domain:docs.example.test)";
    for url in [
        "http://docs.example.test/page",
        "http://DOCS.Example.TEST/page",
        "http://docs.example.test:8080/page",
    ] {
        assert_eq!(under_allow_rule(rule, url).await, (0, 1), "{url}: matches");
    }
    for url in [
        "http://api.docs.example.test/page",
        "http://docs.example.test.evil.test/page",
        "http://evildocs.example.test/page",
        "http://docs.example.test@evil.test/page",
    ] {
        assert_eq!(
            under_allow_rule(rule, url).await,
            (1, 0),
            "{url}: does not match"
        );
    }
}

#[tokio::test]
async fn web_wildcard_domain_rules_ts_0613_ts_0614() {
    let rule = "WebFetch(domain:*.example.test)";
    for url in ["http://a.example.test/page", "http://A.B.EXAMPLE.TEST/page"] {
        assert_eq!(under_allow_rule(rule, url).await, (0, 1), "{url}: matches");
    }
    for url in [
        "http://example.test/page",
        "http://evilexample.test/page",
        "http://a.example.test.evil.test/page",
    ] {
        assert_eq!(
            under_allow_rule(rule, url).await,
            (1, 0),
            "{url}: does not match"
        );
    }
}

#[test]
fn web_domain_specifiers() {
    assert!(domain_matches(
        "domain:docs.example.test",
        "docs.example.test"
    ));
    assert!(domain_matches(
        "domain:DOCS.example.test",
        "docs.EXAMPLE.test"
    ));
    assert!(!domain_matches(
        "domain:docs.example.test",
        "api.docs.example.test"
    ));
    assert!(domain_matches("domain:*.example.test", "a.b.example.test"));
    assert!(!domain_matches("domain:*.example.test", "example.test"));
    assert!(!domain_matches("domain:*.example.test", ".example.test"));
    assert!(!domain_matches("domain:*.", "a."));
    assert!(!domain_matches("other:x", "x"));
    assert!(!domain_matches("domain:", ""));
}

// ---- C001-T-119: C001-TS-0608 and C001-TS-0609 as written ----------------------------------------

use common::settings::{Opts, Project, Seen, observe, recording_deny};
use oxigent_core::settings::sources::Source;

fn page() -> Value {
    fetch("http://docs.example.test/page")
}

#[tokio::test]
async fn web_an_untrusted_shared_allow_rule_does_not_approve_ts_0608() {
    let p = Project::new("ts0608");
    p.project(json!({"permissions": {"allow": ["WebFetch(domain:docs.example.test)"]}}));
    let (callback, asked) = recording_deny();
    let s = p.start_with(
        &p.cwd,
        &[Source::Project],
        false,
        None,
        Some(callback),
        &Opts::default(),
    );
    assert_eq!(
        observe(s.engine, &asked, "WebFetch", page()).await,
        Seen::Asked,
        "invoked once, 0 page requests"
    );
}

#[tokio::test]
async fn web_user_configuration_resolves_the_call_ts_0609() {
    let rows: [(&str, Seen); 4] = [
        ("option allow", Seen::Silent),
        ("user deny", Seen::Denied),
        ("bypass", Seen::Silent),
        ("dontAsk", Seen::Denied),
    ];
    for (configuration, expected) in rows {
        let p = Project::new("ts0609");
        let mut o = Opts::default();
        let mut sources = vec![];
        match configuration {
            "option allow" => o.rules.push((
                RuleBehavior::Allow,
                "WebFetch(domain:docs.example.test)".to_owned(),
            )),
            "user deny" => {
                p.user(json!({"permissions": {"deny": ["WebFetch"]}}));
                sources.push(Source::User);
            }
            "bypass" => o.mode = Some(PermissionMode::BypassPermissions),
            _ => o.mode = Some(PermissionMode::DontAsk),
        }
        let (callback, asked) = recording_deny();
        let s = p.start_with(&p.cwd, &sources, false, None, Some(callback), &o);
        assert_eq!(
            observe(s.engine, &asked, "WebFetch", page()).await,
            expected,
            "{configuration}"
        );
    }
}
