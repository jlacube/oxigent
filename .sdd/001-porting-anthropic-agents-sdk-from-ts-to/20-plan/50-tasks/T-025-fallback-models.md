---
id: "C001-T-025"
title: "Fallback models after a refusal and after persistent overload"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: todo
depends_on: [C001-T-015, C001-T-023]
implements: [C001-REQ-0213, C001-REQ-0214, C001-REQ-0215]
satisfies_ac: []
verified_by: [C001-TS-02026, C001-TS-02027, C001-TS-02028, C001-TS-02029, C001-TS-02030, C001-TS-02031, C001-TS-02032]
components: [C001-COMP-002, C001-COMP-003, C001-COMP-014]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-025 — Fallback models

## Intent

Validate the fallback-model option, switch to the next fallback model after a refusal and after
persistent overload as C001-REQ-0214 and C001-REQ-0215 state, and report the switch.

- **Interfaces:** C001-IF-001 §4; C001-IF-014 §7.
- **DoD:** C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/session/fallback.rs` › fallback selection | Refusal and overload triggers |
| modify | `crates/oxigent-model/src/retry.rs` › overload exhaustion signal | Tells the runtime that overload persisted |
| add | `crates/oxigent-core/tests/fallback.rs` › tests | Both triggers, validation |

## Preconditions

- C001-T-015 and C001-T-023 done.

## Step outline (no production code)

1. Validate fallback models at options validation (C001-REQ-0213); error surfaced by C001-T-027.
2. On a refusal, retry the turn's request with the next fallback model (C001-REQ-0214).
3. When the retry loop reports persistent overload, switch to the fallback model (C001-REQ-0215).
4. Account usage per actual model (C001-T-016) and record the model used.

## Verification

- `cargo test -p oxigent-core --test fallback`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-002)
- [ ] Progress reported
