---
id: "C001-T-012"
title: "Mock Messages API server on a paused clock, with SSE fixtures"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-007]
implements: [C001-REQ-0123]
satisfies_ac: []
verified_by: [C001-TC-010]
components: [C001-COMP-002, C001-COMP-015]
risk_refs: [C001-RISK-007]
estimate: M
report: { commit: 2aa1675, completed_at: 2026-11-29, notes: "hyper mock server with script DSL, paused-clock delays, cut streams, request log, 8 SSE fixtures, standalone mock-api binary" }
---

# C001-T-012 — Mock Messages API server on a paused clock

## Intent

Provide the local HTTP test double of the Messages API that transport, retry, facade and CLI tests
use through the public base-URL option: scripted SSE streams, status codes, `retry-after` headers,
cut streams and slow headers, with request recording. It runs in-process on the tokio runtime so
retry and timeout tests can use a paused clock.

- **Interfaces:** C001-IF-014 §2, §5, §7.
- **Scenario (`60-test-plan.md` §8, critic CR-12):** C001-TS-01044 needs partial messages, so it runs in the C001-T-024 extension of C001-TC-010 (`partial_messages.rs`); this task owns the self-test part of C001-TC-010.
- **DoD:** C001-DOD-002, C001-DOD-012, C001-DOD-020 (mock target of the network test).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/src/mock_api/` › server, script DSL, request log | Bound to `127.0.0.1:0`; serves `POST /v1/messages` |
| add | `crates/oxigent-it/fixtures/sse/` › recorded SSE streams | Text, tool use, thinking, refusal, `max_tokens`, unknown event types, cut stream |
| add | `crates/oxigent-it/src/mock_api/standalone.rs` › binary target | Same server as a process for CLI tests (C001-T-077) |

## Preconditions

- C001-T-007 done.

## Step outline (no production code)

1. Implement the server with hyper: one script per expected request, each a status, headers and an SSE body with optional delays and an optional cut point.
2. Record each request (headers with secrets kept only in test memory, body as JSON) for assertions.
3. Write fixture SSE files from the documented event shapes; include unknown event types (C001-REQ-0123 needs them).
4. Provide a paused-clock mode: delays use `tokio::time::sleep` so tests advance time deterministically.
5. Self-tests for scripting, recording and cut streams.

## Verification

- `cargo test -p oxigent-it mock_api`

## Done when

- [ ] The server serves every fixture and records requests
- [ ] Paused-clock delays advance deterministically in tests
- [ ] Progress reported
