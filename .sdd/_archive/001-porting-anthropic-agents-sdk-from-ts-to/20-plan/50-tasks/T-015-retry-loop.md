---
id: "C001-T-015"
title: "Retry loop, failure classification and failed-request reporting"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-013]
implements: [C001-REQ-0221, C001-REQ-0222, C001-REQ-0223, C001-REQ-0224, C001-REQ-0226, C001-REQ-0235]
satisfies_ac: []
verified_by: [C001-TC-013]
components: [C001-COMP-002, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: e2fe66c, completed_at: 2026-11-29, notes: "RetryPolicy + ERR-CFG-018, retry driver with jittered backoff, retry-after floor, header timeout, no retry after emission; paused-clock tests" }
---

# C001-T-015 — Retry loop, failure classification and failed-request reporting

## Intent

Own the retry behaviour of C001-IF-014 §7 under the policy of C001-IF-001 §4: classify each
failure, honour `retry-after` up to 60 s, apply backoff with jitter kept within `max_backoff`, bound
the wait for response headers, never retry once content was emitted, report each retry, and turn a
final failure into the assistant error message of C001-REQ-0224.

- **Interfaces:** C001-IF-014 §7; C001-IF-001 §4, §13; errors.md §3.
- **ADRs:** C001-ADR-001 point 6.
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** the result and API retry messages of a query over HTTP run in the C001-T-117 extension of C001-TC-013 (`retry_http.rs`), and the policy option scenarios C001-TS-02073 and C001-TS-02074 in C001-TC-025 (C001-T-114); this task owns the driver-level part of C001-TC-013.
- **DoD:** C001-DOD-002, C001-DOD-015 (cancellation drops the request).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-model/src/retry.rs` › retry driver and classifier | Header timeout via `tokio::time::timeout`; `retry-after` as seconds or HTTP date |
| add | `crates/oxigent-model/src/policy.rs` › `RetryPolicy` validation | Inconsistent policy rejected (C001-REQ-0235), surfaced by the facade |
| add | `crates/oxigent-model/tests/retry.rs` › paused-clock tests | Driver-level paused-clock tests against the mock Messages API server (module level) |

## Preconditions

- C001-T-013 done.

## Step outline (no production code)

1. Classify statuses, connection errors, header timeouts and stream errors per C001-IF-014 §7 into retryable and final categories; a 300–399 status is final, ERR-API-009 through the redirect rule of C001-T-011 (C001-REQ-0241, Q-apiredirect-01).
2. Implement the loop with jittered exponential backoff inside `max_backoff` and the attempt limit of the policy; emit a retry notice per attempt for the runtime to report (C001-REQ-0222).
3. Stop retrying once any content event was forwarded (C001-REQ-0226).
4. Map the final failure to the error category of errors.md §3 for the assistant error message (C001-REQ-0224).
5. Validate the policy values at options validation (C001-REQ-0235).
6. Tests on the paused clock assert attempt counts and waits exactly.

## Verification

- `cargo test -p oxigent-model retry policy`

## Done when

- [ ] The module-level part of C001-TC-013 passes on Linux, macOS and Windows: each status and failure of C001-IF-014 §7 classified, attempt counts and backoff delays with jitter kept within `max_backoff`, `retry-after` floors, the header timeout, no retry after a forwarded content event, policy validation; its scenarios count through the C001-T-117 extension and C001-TC-025 (C001-DOD-002)
- [ ] Dropping the request future closes the connection (checked through the mock server)
- [ ] Progress reported
