---
id: "C001-T-028"
title: "Client sessions: pending inputs, result matching and image input"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-023, C001-T-027]
implements: [C001-REQ-0111, C001-REQ-0112, C001-REQ-0113, C001-REQ-0114, C001-REQ-0115, C001-REQ-0153]
satisfies_ac: []
verified_by: [C001-TS-01003, C001-TS-01004, C001-TS-01021, C001-TS-01022, C001-TS-01023, C001-TS-01024, C001-TS-01025, C001-TS-01027, C001-TS-01028, C001-TS-01029, C001-TS-01030, C001-TS-01101, C001-TS-01104, C001-TS-01105, C001-TS-01106, C001-TS-02092, C001-TS-02093]
components: [C001-COMP-003, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: 8f3d01c, completed_at: 2026-11-30, notes: "pending inputs, result matching, images, redirect and in-process tests; C001-TS-01026 runs in interrupt.rs (9923caf)" }
---

# C001-T-028 — Client sessions: pending inputs, result matching and image input

## Intent

Make `Client` a multi-turn session: a message sent while idle starts a turn, a message sent during
a turn is delivered at the next request boundary, undelivered messages start a new turn, each
result names the messages it answers; image content is sent and invalid image data is rejected
before it reaches the session.

- **Interfaces:** C001-IF-001 §2; C001-IF-002 §3; C001-IF-014 §2 "Redirects", §7.
- **Redirect scenarios (C001-REQ-0241; Q-apiredirect-01, 10-spec Round 14, "Never follow"):** this task writes and runs C001-TC-103. C001-TS-02092 and C001-TS-02093 observe the turn result of `query()` over HTTP, so they need the HTTPS transport (C001-T-013, through C001-T-027 and C001-T-015) and the turn loop (C001-T-023), which this is the first task to have together. The rule itself is built by C001-T-011 and applied by C001-T-013 and C001-T-015.
- **Extensions split off (`60-test-plan.md` §8 and §11 items 31 and 43, critic CR-12 and CR-14):** this is the first task with `query()` over HTTP and the turn loop together, so the test plan sends further `@mock-http` and options-builder scenarios here. They are whole extensions, moved into two tasks that depend on this one to keep it within the L cap: C001-T-115 (the extensions of C001-TC-009, C001-TC-008, C001-TC-011 and C001-TC-021) and C001-T-116 (the extensions of C001-TC-012 and C001-TC-018, and C001-TC-107). This task keeps C001-TC-007, its client scenarios and C001-TC-103, and establishes the `oxigent-it` pattern (`mock-api` behind the base-URL option, request-log assertions) that both reuse.
- **Moved out (defect D-004, closed; hand-off §5):** C001-TS-01026 interrupts a turn, so it runs in `crates/oxigent/tests/interrupt.rs` and is verified by C001-T-030.
- **DoD:** C001-DOD-001, C001-DOD-002 (redirect scenarios).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/session/pending.rs` › pending-input queue | Delivery at request boundaries |
| add | `crates/oxigent/src/input.rs` › user input validation | Image media type and base64 checks |
| add | `crates/oxigent/tests/client_turns.rs` › tests | Idle send, send during turn, matching, images |
| add | `crates/oxigent/tests/ui/` › compile-fail case for C001-TS-01101 and its expected `.stderr` | An `ImageMediaType` value "image/bmp" is rejected because the enum has no such variant; run by the `trybuild` driver of C001-T-027 |
| add | `crates/oxigent-it/tests/in_process.rs` › child-process sampling tests | C001-TC-007: C001-TS-01003 (tool-using `query()`, mocked model client) and C001-TS-01004 (`query()` over HTTP against the mock Messages API server) |
| add | `crates/oxigent-it/tests/api_redirect.rs` › redirect tests | C001-TC-103: C001-TS-02092 (HTTP 300 to 399 naming a second recording server: not followed, not retried, status named, no credential sent there) and C001-TS-02093 (a 307 to the same server with a bearer token: not followed) |

## Preconditions

- C001-T-023 and C001-T-027 done (`query()`, the tool-use cycle and, through C001-T-015, the HTTPS transport and the mock Messages API server of C001-T-012 are available).

## Step outline (no production code)

1. Queue inputs in the session task; deliver queued inputs in the next request of the running turn (C001-REQ-0112) or start a turn (C001-REQ-0111, C001-REQ-0113).
2. Record which input IDs each result answers (C001-REQ-0114).
3. Validate image blocks in the facade before sending (C001-REQ-0153) and send valid ones (C001-REQ-0115).
4. Add the C001-TS-01101 compile-fail case to `crates/oxigent/tests/ui/`.
5. Write `in_process.rs` (C001-TC-007, C001-REQ-0102): sample the child processes of the test process every 10 ms during each `query()`; C001-TS-01003 scripts an "echo" tool call through the mocked model client of C001-T-009, C001-TS-01004 points the base URL at the mock Messages API server and checks its request log for exactly one `POST /v1/messages`.
6. Write `api_redirect.rs` (C001-TC-103): script `mock-api` with the 3xx answers of C001-TS-02092 whose `Location` names a second recording server R on another `127.0.0.1` port, and the same-server 307 of C001-TS-02093 with `ANTHROPIC_AUTH_TOKEN`; assert from the request logs of both servers that no request reached the `Location`, that no credential header reached R, that no API retry message was emitted under the default retry policy, and that the turn result text names the status with `api_error_status` absent (C001-REQ-0225).

## Verification

- `cargo test -p oxigent --test client_turns`
- `cargo test -p oxigent --test facade` (Linux runs the compile-fail cases)
- `cargo test -p oxigent-it --test in_process`
- `cargo test -p oxigent-it --test api_redirect`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001)
- [ ] Progress reported
