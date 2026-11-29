---
id: "C001-T-070"
title: "Fork sessions"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: todo
depends_on: [C001-T-068]
implements: [C001-REQ-0921, C001-REQ-0922, C001-REQ-0923, C001-REQ-0924]
satisfies_ac: []
verified_by: [C001-TS-0928, C001-TS-0929, C001-TS-0930, C001-TS-0931]
components: [C001-COMP-007, C001-COMP-014]
risk_refs: []
estimate: S
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-070 — Fork sessions

## Intent

Fork a resumed or continued session into a new session ID, leaving the original transcript
unchanged; refuse fork without a session to fork; allow forking a session that is open elsewhere
(read without taking its lock).

- **Interfaces:** C001-IF-001 §10; C001-IF-010 §4, §5.
- **DoD:** C001-DOD-009.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/fork.rs` › fork | Copy records up to the end into a new transcript |
| modify | `crates/oxigent/src/options.rs` › fork option validation | Needs resume or continue |
| add | `crates/oxigent-core/tests/fork.rs` › tests | Every scenario |

## Preconditions

- C001-T-068 done.

## Step outline (no production code)

1. Create a new session with copied history (C001-REQ-0921); the original file stays byte-identical (C001-REQ-0922).
2. Validate that fork has a session to fork (C001-REQ-0923).
3. Read an open session's transcript without its lock (C001-REQ-0924).

## Verification

- `cargo test -p oxigent-core --test fork`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-009)
- [ ] Progress reported
