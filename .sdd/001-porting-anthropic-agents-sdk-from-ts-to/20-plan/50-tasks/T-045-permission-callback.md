---
id: "C001-T-045"
title: "Permission callback, narrowest suggestions and changed input"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: todo
depends_on: [C001-T-043]
implements: [C001-REQ-0748, C001-REQ-0749, C001-REQ-0750, C001-REQ-0751, C001-REQ-0752, C001-REQ-0753, C001-REQ-0754, C001-REQ-0755, C001-REQ-0756, C001-REQ-0767, C001-REQ-0768]
satisfies_ac: []
verified_by: [C001-TS-0763, C001-TS-0764, C001-TS-0765, C001-TS-0766, C001-TS-0767, C001-TS-0768, C001-TS-0769, C001-TS-0770, C001-TS-0771, C001-TS-0788, C001-TS-0789, C001-TS-0793, C001-TS-0794]
components: [C001-COMP-005, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-045 — Permission callback, narrowest suggestions and changed input

## Intent

Call the permission handler on the ask outcome, on its own task and without a time limit, with
suggestions that name only the narrowest rule for the call's own target (a path rule, never a
working directory, for file reads); run allowed calls; validate a callback-changed input and
re-check it against deny rules; use the callback's message as the denial reason; support deny with
interrupt; end waiting on interrupt or cancel; deny when the callback fails or panics.

- **Interfaces:** C001-IF-001 §8; C001-IF-011 §9; C001-IF-002 §6.
- **Constraints:** C001-CON-18.
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent/src/permission.rs` › `PermissionHandler` trait, request and response types | Public API of C001-IF-001 §8 |
| add | `crates/oxigent-core/src/permission/callback.rs` › callback stage | Spawned task, cancellation, panic to deny |
| add | `crates/oxigent-core/src/permission/suggest.rs` › suggestion builder | Narrowest rule per C001-IF-011 §9 |
| add | `crates/oxigent-core/tests/callback.rs` › tests with the recording permission handler | Every scenario |

## Preconditions

- C001-T-043 done.

## Step outline (no production code)

1. Define the public handler trait and its types; call it on ask (C001-REQ-0748) with no timeout (C001-REQ-0754).
2. Build suggestions naming the call's own target only (C001-REQ-0749, C001-REQ-0768).
3. Run an allowed call (C001-REQ-0750); validate a changed input (C001-REQ-0751) and re-check it against deny rules (C001-REQ-0767).
4. Use the message as the denial reason (C001-REQ-0752); interrupt the turn on deny-with-interrupt (C001-REQ-0753).
5. Abandon the wait on interrupt or cancel (C001-REQ-0755); deny on error or panic with a warning (C001-REQ-0756).

## Verification

- `cargo test -p oxigent-core --test callback`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-007)
- [ ] Progress reported
