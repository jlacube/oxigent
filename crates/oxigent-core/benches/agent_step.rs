//! C001-TC-091 (C001-T-104, C001-T-089): the C001-NFR-001 benchmark of SDK-side time per agent
//! step, in the four scenarios of the NFR's method.
//!
//! - **(a) text-only step:** a one-shot query whose one response is text with stop reason
//!   `end_turn`; one step per query.
//! - **(b) one tool call through permission evaluation and dispatch:** response 1 calls a no-op
//!   tool, response 2 is text; the query's time is divided by its 2 steps.
//! - **(c) four read-only tool calls run concurrently:** response 1 calls the no-op read-only
//!   tool four times, response 2 is text; 2 steps.
//! - **(d) compaction threshold check without a summary request:** the threshold is configured
//!   at 100 000 tokens; response 1 calls the no-op tool and reports a context of 99 000 tokens,
//!   so the check before request 2 runs and does not compact; response 2 is text; 2 steps. The
//!   query fails if a summary request is sent (it is not scripted).
//!
//! Every query starts the way the facade starts one: it loads the user, project and local
//! settings files, each with permission rules, merges them and builds the permission engine from
//! the merged rules (the gate of every tool call); persistence is on, so the session writes its
//! transcript to a temporary storage directory. The settings loading, the engine and the
//! transcript writes are inside the measured time. The mocked model client answers with zero
//! latency and the tools are no-op tools, so the time measured is the runtime's own.
//! `iter_custom` records each query's duration; `scripts/ci/bench_p95.py` takes the p95 over the
//! criterion samples (each a batch mean) and gates it at 5 ms on Linux.
#![allow(missing_docs)] // criterion's macros generate undocumented items
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // benchmark code

#[path = "../tests/common/mod.rs"]
mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::settings::Project;
use common::{Echo, echo_call, prompt, response, response_usage, spec_with, text};
use criterion::{Criterion, criterion_group, criterion_main};
use futures_util::StreamExt;
use oxigent_core::session::start_query;
use oxigent_core::settings::sources::Source;
use oxigent_core::store::transcript::Transcript;
use oxigent_model::mock::MockModelClient;
use oxigent_protocol::Message;
use serde_json::json;

/// The configured compaction threshold of scenario (d), the minimum the options accept.
const THRESHOLD: u64 = 100_000;

/// A project with rules in its three settings layers; every rule is evaluated for the no-op
/// tool's calls, and the allow rule of the user layer lets them through.
fn project(name: &str) -> Project {
    let p = Project::new(name);
    p.user(json!({"permissions": {
        "allow": ["echo", "Read(./src/**)"],
        "deny": ["Bash(rm -rf:*)"]
    }}));
    p.project(json!({"permissions": {
        "allow": ["Grep", "Glob"],
        "deny": ["Write(./secrets/**)"],
        "ask": ["Bash(git push:*)"]
    }}));
    p.local(json!({"permissions": {
        "allow": ["Bash(cargo test:*)"],
        "deny": ["WebFetch"]
    }}));
    p
}

/// One scenario: its steps per query, its tools, its threshold and its scripted responses.
struct Scenario {
    steps: u32,
    requests: usize,
    tools: Vec<Echo>,
    threshold: Option<u64>,
    script: fn(&MockModelClient),
}

/// Runs `iters` queries of `scenario` in `project` and returns their summed duration divided by
/// the steps per query.
fn measure(
    runtime: &tokio::runtime::Runtime,
    project: &Project,
    iters: u64,
    scenario: &Scenario,
) -> Duration {
    let total = runtime.block_on(async {
        let mut total = Duration::ZERO;
        for _ in 0..iters {
            let mock = Arc::new(MockModelClient::new());
            (scenario.script)(&mock);
            let started = Instant::now();
            let start = project.start(
                &project.cwd,
                &[Source::User, Source::Project, Source::Local],
                true,
                None,
                None,
            );
            let mut spec = spec_with(&scenario.tools);
            spec.init.cwd.clone_from(&project.cwd);
            spec.compaction_threshold = scenario.threshold;
            spec.gate = Arc::new(start.engine);
            spec.transcript = Some(Arc::new(
                Transcript::new(&project.storage, &project.cwd, spec.session_id)
                    .with_mode(Arc::clone(&start.mode)),
            ));
            let stream = start_query(spec, Arc::clone(&mock) as _, prompt("Go"));
            let messages: Vec<_> = stream.collect().await;
            total += started.elapsed();
            match messages.last() {
                Some(Message::Result(result)) => assert!(!result.is_error, "{result:?}"),
                other => panic!("no result: {other:?}"),
            }
            assert_eq!(mock.requests().len(), scenario.requests);
        }
        total
    });
    // The transcripts of this batch, outside the measured time.
    let _ = std::fs::remove_dir_all(project.storage.join("projects"));
    total / scenario.steps
}

fn agent_step(c: &mut Criterion) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let project = project("agent-step");
    let noop = Echo::new("echo");
    let scenarios = [
        (
            "a_text_only",
            Scenario {
                steps: 1,
                requests: 1,
                tools: Vec::new(),
                threshold: None,
                script: |mock| mock.push(response("msg_1", &[text("Done")], "end_turn")),
            },
        ),
        (
            "b_one_tool_call",
            Scenario {
                steps: 2,
                requests: 2,
                tools: vec![noop.clone()],
                threshold: None,
                script: |mock| {
                    mock.push(response(
                        "msg_1",
                        &[echo_call("t1", json!({"text": "x"}))],
                        "tool_use",
                    ));
                    mock.push(response("msg_2", &[text("Done")], "end_turn"));
                },
            },
        ),
        (
            "c_four_concurrent_read_only_calls",
            Scenario {
                steps: 2,
                requests: 2,
                tools: vec![noop.clone()],
                threshold: None,
                script: |mock| {
                    mock.push(response(
                        "msg_1",
                        &[
                            echo_call("t1", json!({"text": "1"})),
                            echo_call("t2", json!({"text": "2"})),
                            echo_call("t3", json!({"text": "3"})),
                            echo_call("t4", json!({"text": "4"})),
                        ],
                        "tool_use",
                    ));
                    mock.push(response("msg_2", &[text("Done")], "end_turn"));
                },
            },
        ),
        (
            "d_compaction_check_no_summary",
            Scenario {
                steps: 2,
                requests: 2,
                tools: vec![noop.clone()],
                threshold: Some(THRESHOLD),
                script: |mock| {
                    mock.push(response_usage(
                        "msg_1",
                        &[echo_call("t1", json!({"text": "x"}))],
                        "tool_use",
                        json!({"input_tokens": THRESHOLD - 1_000, "output_tokens": 1}),
                        json!({"output_tokens": 10}),
                    ));
                    mock.push(response("msg_2", &[text("Done")], "end_turn"));
                },
            },
        ),
    ];
    let mut group = c.benchmark_group("agent_step");
    group.sample_size(100);
    group.measurement_time(Duration::from_secs(5));
    for (name, scenario) in &scenarios {
        group.bench_function(*name, |b| {
            b.iter_custom(|iters| measure(&runtime, &project, iters, scenario));
        });
    }
    group.finish();
    let _ = std::fs::remove_dir_all(&project.cwd);
    let _ = std::fs::remove_dir_all(&project.storage);
}

criterion_group!(benches, agent_step);
criterion_main!(benches);
