---
id: "C001-T-030"
title: "Interrupt, cancel, close and drop"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: blocked
depends_on: [C001-T-024, C001-T-028]
implements: [C001-REQ-0137, C001-REQ-0138, C001-REQ-0139, C001-REQ-0140, C001-REQ-0141, C001-REQ-0142, C001-REQ-0143, C001-REQ-0154, C001-NFR-002]
satisfies_ac: []
verified_by: [C001-TS-01070, C001-TS-01071, C001-TS-01072, C001-TS-01073, C001-TS-01074, C001-TS-01075, C001-TS-01076, C001-TS-01077, C001-TS-01078, C001-TS-01079, C001-TS-01080, C001-TS-01081, C001-TS-01082, C001-TS-01083, C001-TS-01084, C001-TS-01085, C001-TS-01107, C001-TS-01108, C001-TS-01047, C001-TS-01050, C001-TS-01054, C001-TS-01056, C001-TS-03024, C001-TS-01026]
components: [C001-COMP-003, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: "blocked: D-005: the budget row of C001-TS-01074 contradicts C001-TS-01065 (no next request); everything else done in 9923caf" }
---

# C001-T-030 — Interrupt, cancel, close and drop

## Intent

Implement the cancellation token tree of C001-IF-001 §14 (session, turn, call): interrupt ends the
running turn with `aborted_tools` and closes calls left without a result; an interrupt while idle
is accepted; cancel ends a query or session; dropping the stream or the last `Client` handle stops
work; close ends a session, a repeated close completes, and a closed session rejects use. Handlers
on their own tasks are abandoned without waiting (C001-CON-18).

- **Interfaces:** C001-IF-001 §14; `60-architecture/sequences/interrupt.md`.
- **Scenarios added by the plan re-review (`60-test-plan.md` §8, critic CR-12):** the interrupt and cancel rows of C001-TS-01047 (partial messages, hence the dependency on C001-T-024), C001-TS-01050, the two interrupt rows of C001-TS-01054 and the `aborted_tools` row of C001-TS-01056 in C001-TC-028, and C001-TS-03024 as the extension of C001-TC-019. They are rows of behaviour this task already drives through the delayed tool, so the task stays L with 23 scenarios (critic CR-14 reviewed).
- **Spec revision of 2026-12-02:** C001-TS-01074 lost its spent-budget row (defect D-005; Q-budgetrow-01, 10-spec questions-log Round 17): the turn refused once the budget is spent is C001-TS-01065 (C001-T-029). The task resumes against the two remaining rows. C001-TS-01026 moves here from C001-T-028 (defect D-004, closed; hand-off §5): it interrupts a turn and already runs in `interrupt.rs`. With 24 scenarios the task stays L at the sizing limit of `10-strategy.md` §6; the added scenario's test exists (9923caf).
- **DoD:** C001-DOD-001, C001-DOD-003, C001-DOD-015 (SDK half; measured in C001-T-090).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/session/cancel.rs` › token tree | Child tokens per turn and call |
| modify | `crates/oxigent/src/client.rs` › `interrupt()`, `cancel()`, `close()`, `Drop` | Public operations |
| add | `crates/oxigent/tests/interrupt.rs` › tests with the delayed tool | Every scenario; the interrupt and cancel rows of C001-TS-01047, C001-TS-01050, the interrupt rows of C001-TS-01054, the `aborted_tools` row of C001-TS-01056; C001-TS-03024 as the extension of C001-TC-019; C001-TS-01026 (from C001-T-028); C001-TS-01074 with the "max_tokens" and max-turns rows only (the spent-budget row removed) |

## Preconditions

- C001-T-024 and C001-T-028 done.

## Step outline (no production code)

1. Build the token tree; interrupt cancels the turn token; cancel and drop cancel the session token.
2. On interrupt, close every open tool call with an interrupted result and end with `aborted_tools` (C001-REQ-0137, C001-REQ-0138); idle interrupt is a no-op success (C001-REQ-0139).
3. Cancel ends the stream promptly (C001-REQ-0140); drop of the last handle cancels (C001-REQ-0141).
4. Close ends the session after flushing; repeated close completes; later calls give the closed-session error (C001-REQ-0142, C001-REQ-0143, C001-REQ-0154).
5. Tests use the delayed tool and assert stream end within the C001-NFR-002 bound on the paused clock.

## Verification

- `cargo test -p oxigent --test interrupt`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows, C001-TS-01047, C001-TS-01054 and C001-TS-01056 with the rows `60-test-plan.md` §8 gives this task (C001-DOD-001, C001-DOD-003)
- [ ] No spawned task outlives a cancelled session (checked by a task-count probe)
- [ ] Progress reported
