---
id: "C001-T-117"
title: "Retry and diagnostics scenarios over HTTP"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-029]
implements: [C001-REQ-0221, C001-REQ-0222, C001-REQ-0223, C001-REQ-0224, C001-REQ-0226, C001-REQ-0151, C001-REQ-0152]
satisfies_ac: []
verified_by: [C001-TS-02040, C001-TS-02041, C001-TS-02042, C001-TS-02043, C001-TS-02044, C001-TS-02045, C001-TS-02046, C001-TS-02047, C001-TS-02048, C001-TS-02049, C001-TS-02052, C001-TS-02053, C001-TS-02071, C001-TS-02083, C001-TS-01097, C001-TS-01098, C001-TS-01099, C001-TS-01100, C001-TS-01103]
components: [C001-COMP-002, C001-COMP-003, C001-COMP-014]
risk_refs: [C001-RISK-025]
estimate: L
report: { commit: 18ae23a, completed_at: 2026-11-30, notes: "retry_http and diagnostics extensions; adds a per-request debug trace in the session task" }
---

# C001-T-117 — Retry and diagnostics scenarios over HTTP

## Intent

Run, as written, the retry scenarios of C001-T-015 and the diagnostics scenarios of C001-T-018 that
observe the result and API retry messages of a query over HTTP, the unpriced-model warning of
C001-T-016 or a retried request (`60-test-plan.md` §8 rule 1). The test plan gave these extensions to
C001-T-029; the plan re-review split them into this task to keep C001-T-029 within the L cap
(critic CR-14).

- **Extension of C001-TC-013 (`crates/oxigent-it/tests/retry_http.rs`):** C001-TS-02040 to C001-TS-02049, C001-TS-02052, C001-TS-02053, C001-TS-02071 and C001-TS-02083, on the paused clock of `mock-api`.
- **Extension of C001-TC-016 (`crates/oxigent-it/tests/diagnostics.rs`):** C001-TS-01097 to C001-TS-01100 and C001-TS-01103, with the recording diagnostics sink of C001-T-021.
- **Interfaces:** C001-IF-014 §7; C001-IF-001 §4, §12, §13; `errors.md` §3, §5.
- **DoD:** C001-DOD-001, C001-DOD-002, C001-DOD-021 (diagnostics stay in process).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/retry_http.rs` › tests through `query()` against `mock-api` | Extension of C001-TC-013: attempt counts, waits, retry messages and final results on the paused clock |
| add | `crates/oxigent-it/tests/diagnostics.rs` › tests through `query()` with the recording sink | Extension of C001-TC-016 |

## Preconditions

- C001-T-029 done; through it C001-T-015, C001-T-016, C001-T-018, C001-T-021, C001-T-023 and C001-T-027.

## Step outline (no production code)

1. Script status sequences, `retry-after` headers, slow headers and cut streams on `mock-api`; advance the paused clock and assert each API retry message (attempt, maximum, delay, status, category) and the final result.
2. Diagnostics: run queries with the recording sink, the `tracing` forwarding feature and no sink; assert records, levels, session IDs and that no secret appears; for C001-TS-01099 assert nothing reached a standard stream, a file outside the working directory or the network.
3. A failure that shows a defect in a rule is fixed in the module of the task that built it, with its module-level test extended.

## Verification

- `cargo test -p oxigent-it --test retry_http`
- `cargo test -p oxigent-it --test diagnostics`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001, C001-DOD-002)
- [ ] The retry tests take no real time beyond the test harness (paused clock)
- [ ] Progress reported
