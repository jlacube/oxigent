//! C001-TC-091, early part (C001-T-104): the C001-NFR-001 benchmark of SDK-side time per agent
//! step, scenarios (a) and (b), information only. C001-T-089 adds scenarios (c) and (d),
//! persistence, three settings layers, the p95 reporter and the 5 ms gate.
//!
//! - **(a) text-only step:** a one-shot query whose one response is text with stop reason
//!   `end_turn`; one step per query.
//! - **(b) one tool call through dispatch:** a one-shot query whose response 1 is a call of a
//!   no-op tool (through the interim permission gate) and whose response 2 is text; the query's
//!   time is divided by its 2 steps.
//!
//! The mocked model client answers with zero latency, so the time measured is the runtime's own:
//! session start, request assembly, stream assembly, dispatch, result building. `iter_custom`
//! records each query's duration; criterion runs at least 1 000 of them per scenario.
#![allow(missing_docs)] // criterion's macros generate undocumented items
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // benchmark code

#[path = "../tests/common/mod.rs"]
mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{Echo, echo_call, prompt, response, spec_with, text};
use criterion::{Criterion, criterion_group, criterion_main};
use futures_util::StreamExt;
use oxigent_core::session::start_query;
use oxigent_model::mock::MockModelClient;
use serde_json::json;

/// Runs `iters` queries scripted by `script` and returns their summed duration divided by
/// `steps` per query.
fn measure(
    runtime: &tokio::runtime::Runtime,
    iters: u64,
    steps: u32,
    tools: &[Echo],
    script: impl Fn(&MockModelClient),
) -> Duration {
    runtime.block_on(async {
        let mut total = Duration::ZERO;
        for _ in 0..iters {
            let mock = MockModelClient::new();
            script(&mock);
            let spec = spec_with(tools);
            let started = Instant::now();
            let stream = start_query(spec, Arc::new(mock), prompt("Go"));
            let messages: Vec<_> = stream.collect().await;
            total += started.elapsed();
            assert!(matches!(
                messages.last(),
                Some(oxigent_protocol::Message::Result(_))
            ));
        }
        total / steps
    })
}

fn agent_step(c: &mut Criterion) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let mut group = c.benchmark_group("agent_step");
    group.sample_size(100);
    group.measurement_time(Duration::from_secs(5));
    group.bench_function("a_text_only", |b| {
        b.iter_custom(|iters| {
            measure(&runtime, iters, 1, &[], |mock| {
                mock.push(response("msg_1", &[text("Done")], "end_turn"));
            })
        });
    });
    let noop = Echo::new("echo");
    group.bench_function("b_one_tool_call", |b| {
        b.iter_custom(|iters| {
            measure(&runtime, iters, 2, std::slice::from_ref(&noop), |mock| {
                mock.push(response(
                    "msg_1",
                    &[echo_call("t1", json!({"text": "x"}))],
                    "tool_use",
                ));
                mock.push(response("msg_2", &[text("Done")], "end_turn"));
            })
        });
    });
    group.finish();
}

criterion_group!(benches, agent_step);
criterion_main!(benches);
