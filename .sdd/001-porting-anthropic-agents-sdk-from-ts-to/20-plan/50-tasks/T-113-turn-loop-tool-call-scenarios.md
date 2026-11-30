---
id: "C001-T-113"
title: "Tool-call and dispatch scenarios through the turn loop"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-023]
implements: [C001-REQ-0304, C001-REQ-0305, C001-REQ-0306, C001-REQ-0307, C001-REQ-0308, C001-REQ-0310, C001-REQ-0318, C001-REQ-0320]
satisfies_ac: []
verified_by: [C001-TS-03002, C001-TS-03007, C001-TS-03009, C001-TS-03045, C001-TS-03010, C001-TS-03014, C001-TS-03015, C001-TS-03016, C001-TS-03017, C001-TS-03018, C001-TS-03022, C001-TS-03023, C001-TS-03032, C001-TS-03033, C001-TS-03036]
components: [C001-COMP-003, C001-COMP-004]
risk_refs: []
estimate: L
report: { commit: 13bc8e5, completed_at: 2026-11-30, notes: "15 CAP-03 scenarios through the session task: tool_calls.rs and dispatch.rs extensions, paused-clock intervals" }
---

# C001-T-113 — Tool-call and dispatch scenarios through the turn loop

## Intent

Run, as written, the CAP-03 scenarios whose rule C001-T-020 (input validation) and C001-T-022
(dispatch) build but whose steps observe request 2 or the result message, which only the turn driver
of C001-T-023 produces. This task was split from C001-T-023 by the plan re-review so that the turn
loop stays within the L cap (critic CR-14); it adds tests and fixes only what they reveal.

- **Extension of C001-TC-018 (`60-test-plan.md` §8):** C001-TS-03002, C001-TS-03007, C001-TS-03009 and C001-TS-03045, scripted tool calls with valid and invalid input through the mocked model client (`crates/oxigent-core/tests/tool_calls.rs`).
- **Extension of C001-TC-020:** C001-TS-03010, C001-TS-03014 to C001-TS-03018, C001-TS-03022, C001-TS-03023, C001-TS-03032, C001-TS-03033 and C001-TS-03036, dispatch order, concurrency, error and panic results as they reach request 2 (`crates/oxigent-core/tests/dispatch.rs`, created by C001-T-022).
- **Interfaces:** C001-IF-001 §7, §14; C001-IF-012 §1, §2; C001-IF-014 §3.
- **Constraints:** C001-CON-18.
- **DoD:** C001-DOD-003.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/tests/tool_calls.rs` › custom-tool call tests | Extension of C001-TC-018 through the session task with the mocked model client |
| modify | `crates/oxigent-core/tests/dispatch.rs` › dispatch tests (created by C001-T-022) | Extension of C001-TC-020: the scenarios as written, asserting request 2 and the result message |

## Preconditions

- C001-T-023 done (through it C001-T-019, C001-T-020, C001-T-021 and C001-T-022).

## Step outline (no production code)

1. Script each scenario's model responses on the mocked model client of C001-T-009 and register the C001-T-021 test tools or a custom tool built through the public `Tool` trait.
2. Assert the tool results in request 2, their order, and the result message as each scenario states.
3. Keep the concurrency scenarios deterministic with the delayed-tool hook and the paused clock.
4. A failure that shows a defect in C001-T-020, C001-T-022 or C001-T-023 is fixed in the module it concerns, with its module-level test extended.

## Verification

- `cargo test -p oxigent-core --test tool_calls`
- `cargo test -p oxigent-core --test dispatch`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-003)
- [ ] The C001-T-022 module-level tests in `dispatch.rs` still pass
- [ ] Progress reported
