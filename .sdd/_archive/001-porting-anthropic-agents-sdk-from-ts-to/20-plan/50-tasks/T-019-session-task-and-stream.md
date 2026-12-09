---
id: "C001-T-019"
title: "Session task, ordered message stream, init and result messages"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-009, C001-T-018]
implements: [C001-REQ-0101, C001-REQ-0103, C001-REQ-0119, C001-REQ-0127, C001-REQ-0128, C001-REQ-0129, C001-REQ-0130, C001-REQ-0131]
satisfies_ac: []
verified_by: [C001-TS-01001, C001-TS-01002, C001-TS-01037, C001-TS-01039]
components: [C001-COMP-003]
risk_refs: []
estimate: L
report: { commit: a253c10, completed_at: 2026-11-30, notes: "session task with ordered stream, turn state machine, init/result builders, assembler; TS-01001/01002/01037/01039" }
---

# C001-T-019 — Session task, ordered message stream, init and result messages

## Intent

Build the heart of the agent runtime: one tokio task per session owning the session state and the
turn state machine of `40-domain/state-machines.md` §1, delivering every message on one ordered
stream, starting with the init message and ending every turn with exactly one result message with
its outcome fields, subtype, terminal reason and error flag. A one-shot query's stream ends after
its result.

- **Interfaces:** C001-IF-001 §2, §14; C001-IF-002 §4, §5; C001-IF-003.
- **Constraints:** C001-CON-15, C001-CON-18.
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** this task runs C001-TS-01001, C001-TS-01002, C001-TS-01037 and C001-TS-01039 (from C001-T-006). C001-TS-01038, C001-TS-01049 and C001-TS-01102 need tool rounds, stop reasons and failed requests and run in the C001-T-023 extension of C001-TC-017; C001-TS-01005, C001-TS-01051 to C001-TS-01054 and C001-TS-01056 need limits, budget and cost and run in its C001-T-029 extension; C001-TS-01050 needs cancel (C001-TC-028, C001-T-030) and C001-TS-01036 the default tool set (C001-TC-067, C001-T-066). C001-T-023 and C001-T-029 extend `session_stream.rs`.
- **DoD:** C001-DOD-001.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/session/mod.rs` › session task, command channel | Owns state; serialises turns |
| add | `crates/oxigent-core/src/session/turn_state.rs` › turn state machine | States and transitions of `state-machines.md` §1 |
| add | `crates/oxigent-core/src/session/result.rs` › result builder | Outcome fields, subtype and terminal-reason pairing, `is_error` |
| add | `crates/oxigent-core/src/session/init.rs` › init message | Fields of C001-IF-002 §4 (credential source, model, tools, mode, cwd) |
| add | `crates/oxigent-core/tests/session_stream.rs` › tests with the mocked model client | Ordering, init, results |

## Preconditions

- C001-T-009 and C001-T-018 done.

## Step outline (no production code)

1. Create the session task with a bounded command channel and an output channel; stream order is the order of production.
2. Implement the turn state machine with explicit transitions; a forbidden transition is an internal error result, never a panic.
3. Emit the init message once per session start with the fields known at this point; later tasks add fields as they land.
4. Build result messages with duration, turns, usage, cost, subtype, terminal reason and the error flag (C001-REQ-0127 to C001-REQ-0131).
5. End the stream of a one-shot query after its result (C001-REQ-0103).

## Verification

- `cargo test -p oxigent-core --test session_stream`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001)
- [ ] No blocking I/O runs on the session task
- [ ] Progress reported
