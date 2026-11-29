---
id: "C001-T-029"
title: "Max-turns and budget limits"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: todo
depends_on: [C001-T-016, C001-T-023, C001-T-027]
implements: [C001-REQ-0132, C001-REQ-0133, C001-REQ-0134, C001-REQ-0135, C001-REQ-0136]
satisfies_ac: []
verified_by: [C001-TS-01057, C001-TS-01058, C001-TS-01059, C001-TS-01060, C001-TS-01062, C001-TS-01063, C001-TS-01064, C001-TS-01065, C001-TS-01066, C001-TS-01067, C001-TS-01068, C001-TS-01069]
components: [C001-COMP-003, C001-COMP-014]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-029 — Max-turns and budget limits

## Intent

Stop a turn at the max-turns limit and when the budget is spent, refuse new turns once the budget
is spent, reject invalid limit values, and require prices when a budget is set.

- **Interfaces:** C001-IF-001 §3; C001-IF-002 §5.
- **Oracle:** C001-TS-01061 runs in C001-T-096.
- **DoD:** C001-DOD-001.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/session/limits.rs` › limit checks | Agent-step counter, budget from session cost |
| add | `crates/oxigent-core/tests/limits.rs` › tests | Every limit scenario |

## Preconditions

- C001-T-016, C001-T-023 and C001-T-027 done.

## Step outline (no production code)

1. Count model requests per turn; at the limit end with the max-turns result (C001-REQ-0132).
2. Check session cost after each response; at the budget end with the budget result (C001-REQ-0133); refuse a new turn when spent (C001-REQ-0134).
3. Validate values (C001-REQ-0135) and require priced models when a budget is set (C001-REQ-0136) at options validation.

## Verification

- `cargo test -p oxigent-core --test limits`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001)
- [ ] Progress reported
