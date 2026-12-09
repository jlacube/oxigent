---
id: "C001-T-029"
title: "Max-turns and budget limits"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-016, C001-T-023, C001-T-025, C001-T-027]
implements: [C001-REQ-0132, C001-REQ-0133, C001-REQ-0134, C001-REQ-0135, C001-REQ-0136]
satisfies_ac: []
verified_by: [C001-TS-01057, C001-TS-01058, C001-TS-01059, C001-TS-01060, C001-TS-01062, C001-TS-01063, C001-TS-01064, C001-TS-01065, C001-TS-01066, C001-TS-01067, C001-TS-01068, C001-TS-01069, C001-TS-01005, C001-TS-01051, C001-TS-01052, C001-TS-01053, C001-TS-01054, C001-TS-01056, C001-TS-01017]
components: [C001-COMP-003, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: c75bed0, completed_at: 2026-11-30, notes: "limits.rs in the session task; TC-027 and the TC-017 extension; builder rows in oxigent/tests/limit_options.rs" }
---

# C001-T-029 — Max-turns and budget limits

## Intent

Stop a turn at the max-turns limit and when the budget is spent, refuse new turns once the budget
is spent, reject invalid limit values, and require prices when a budget is set.

- **Interfaces:** C001-IF-001 §3; C001-IF-002 §5.
- **Oracle:** C001-TS-01061 runs in C001-T-096.
- **Session scenarios (`60-test-plan.md` §8, critic CR-12):** this task writes and runs the C001-T-029 extension of C001-TC-017 (`session_stream.rs`): C001-TS-01005, C001-TS-01051, C001-TS-01052, C001-TS-01053, the rows `completed`, `max_turns`, `budget_exhausted` and `api_error` of C001-TS-01054, and the rows of C001-TS-01056 that §8 gives it, because they need limits, budget and cost; and C001-TS-01017 (from C001-T-023) in C001-TC-027. C001-TS-01068 of C001-TC-027 sets a fallback list, hence the dependency on C001-T-025.
- **Extensions split off (`60-test-plan.md` §11 items 32 and 43, critic CR-14):** the other extensions that the test plan gives this task are whole rows of §8 and run in two tasks that depend on it: C001-T-117 (retry and diagnostics over HTTP, the extensions of C001-TC-013 and C001-TC-016) and C001-T-118 (usage, cost and fallback over HTTP, the extensions of C001-TC-014 and C001-TC-023).
- **DoD:** C001-DOD-001, C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/session/limits.rs` › limit checks | Agent-step counter, budget from session cost |
| add | `crates/oxigent-core/tests/limits.rs` › tests | Every limit scenario; C001-TS-01017 |
| modify | `crates/oxigent-core/tests/session_stream.rs` › session tests (created by C001-T-019) | Extension of C001-TC-017: C001-TS-01005, C001-TS-01051 to C001-TS-01054, C001-TS-01056 (rows per `60-test-plan.md` §8) |

## Preconditions

- C001-T-016, C001-T-023, C001-T-025 and C001-T-027 done.

## Step outline (no production code)

1. Count model requests per turn; at the limit end with the max-turns result (C001-REQ-0132).
2. Check session cost after each response; at the budget end with the budget result (C001-REQ-0133); refuse a new turn when spent (C001-REQ-0134).
3. Validate values (C001-REQ-0135) and require priced models when a budget is set (C001-REQ-0136) at options validation.
4. Extend `session_stream.rs` with the C001-TC-017 rows of this task and `limits.rs` with C001-TS-01017, as written.

## Verification

- `cargo test -p oxigent-core --test limits`
- `cargo test -p oxigent-core --test session_stream`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows, C001-TS-01054 and C001-TS-01056 with the rows `60-test-plan.md` §8 gives this task (C001-DOD-001, C001-DOD-002)
- [ ] Progress reported
