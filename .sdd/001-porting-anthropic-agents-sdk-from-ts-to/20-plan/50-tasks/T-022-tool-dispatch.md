---
id: "C001-T-022"
title: "Tool dispatch: execution, error and panic containment, cancellation and scheduling"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-019, C001-T-020, C001-T-021]
implements: [C001-REQ-0305, C001-REQ-0306, C001-REQ-0307, C001-REQ-0308, C001-REQ-0310, C001-REQ-0311, C001-REQ-0318, C001-REQ-0320]
satisfies_ac: []
verified_by: [C001-TC-020]
components: [C001-COMP-004, C001-COMP-003]
risk_refs: []
estimate: L
report: { commit: 09275b3, completed_at: 2026-11-30, notes: "dispatcher (own-task handlers, panic/err to error results, per-call cancel), read-only grouping, interim gate; module-level TC-020" }
---

# C001-T-022 — Tool dispatch

## Intent

Run validated and approved tool calls: each handler on its own tokio task so a panic becomes an
error result (C001-CON-18), handler errors become error results and the turn goes on, a
cancellation token per call signals interrupt and cancel, consecutive read-only calls run
concurrently and mutating calls alone. Approval goes through an internal permission-gate trait;
this task ships an interim gate (callback if registered, else deny) that C001-T-043 replaces with
the permission engine.

- **Scenarios (`60-test-plan.md` §8, critic CR-12):** the dispatch scenarios run in the C001-T-113 extension of C001-TC-020, because request 2 and the result message come from the turn driver; the permission scenarios run in C001-TC-041 and C001-TC-043, the cancellation scenario in the C001-T-030 extension of C001-TC-019. This task owns the module-level part of C001-TC-020.
- **Interfaces:** C001-IF-001 §7, §14; C001-IF-012 §1; errors.md §2.
- **Constraints:** C001-CON-18.
- **DoD:** C001-DOD-003.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/tools/dispatch.rs` › dispatcher | Validation, gate, spawn, join, result assembly |
| add | `crates/oxigent-core/src/tools/schedule.rs` › read-only grouping | Consecutive read-only calls concurrent; custom tools by their declaration |
| add | `crates/oxigent-core/src/permission/gate.rs` › internal gate trait, interim gate | Replaced by the engine in C001-T-043 |
| add | `crates/oxigent-core/tests/dispatch.rs` › tests with the C001-T-021 doubles | Dispatcher-level tests (module level): order, concurrency, panic, error, cancellation; C001-T-113 adds the scenarios as written to the same file |

## Preconditions

- C001-T-019, C001-T-020 and C001-T-021 done.

## Step outline (no production code)

1. Order each call: validate input, ask the gate, then run (C001-REQ-0305).
2. Spawn handlers on their own tasks; map `Err` to an error result and a join error (panic) to an error result naming the tool (C001-REQ-0307, C001-REQ-0308).
3. Return handler content to the model unchanged (C001-REQ-0306) and keep the turn going after an error (C001-REQ-0310).
4. Give each call a child cancellation token of the turn token (C001-REQ-0311).
5. Group consecutive read-only calls and run them concurrently; results keep request order (C001-REQ-0318, C001-REQ-0320).

## Verification

- `cargo test -p oxigent-core tools::dispatch tools::schedule`
- `cargo test -p oxigent-core --test dispatch`

## Done when

- [ ] The module-level part of C001-TC-020 passes on Linux, macOS and Windows: called directly with test-tool calls, the dispatcher runs read-only calls concurrently and mutating calls one at a time in call order, returns one result per call in call order, turns a handler error or panic into an error result, and drops a cancelled handler's future; its scenarios count through the C001-T-113 extension, C001-TC-041, C001-TC-043 and the C001-T-030 extension of C001-TC-019 (C001-DOD-003)
- [ ] A panicking handler never aborts the session task
- [ ] Progress reported
