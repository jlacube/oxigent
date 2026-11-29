---
id: "C001-T-007"
title: "Protocol types: result, system, permission and diagnostic values"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: blocked
depends_on: [C001-T-006]
implements: [C001-REQ-0129, C001-REQ-0130]
satisfies_ac: []
verified_by: [C001-TS-01053, C001-TS-01054, C001-TS-01055]
components: [C001-COMP-001]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: "blocked: Spec defect: no JSON form for the §6 permission values (IF-002 §8 vs IF-003); work committed with a provisional snake_case form; resolve in C001-T-100." }
---

# C001-T-007 — Protocol types: result, system, permission and diagnostic values

## Intent

Complete `oxigent-protocol` with the result message and its value enums (subtypes, terminal
reasons and their pairing), the system messages (init, status, compact boundary, permission mode,
permission denied), the permission values (`PermissionMode`, `PermissionRule`, `PermissionUpdate`
and destinations) and the diagnostic values.

- **Interfaces:** C001-IF-002 §4 to §7; C001-IF-003.
- **DoD:** C001-DOD-001, DOD-G-03.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-protocol/src/result.rs` › `ResultMessage`, `ResultSubtype`, `TerminalReason` | Subtype paired with each terminal reason (C001-IF-002 §5) |
| add | `crates/oxigent-protocol/src/system.rs` › system message variants | Init, status, compact boundary, mode change, permission denied, retry |
| add | `crates/oxigent-protocol/src/permission.rs` › `PermissionMode`, `PermissionRule`, `PermissionUpdate`, `UpdateDestination` | Types and serde form; the rule grammar parser is C001-T-037 |
| add | `crates/oxigent-protocol/src/diagnostic.rs` › `Diagnostic`, `DiagnosticLevel`, `DiagnosticCode` | Codes of errors.md §5 |

## Preconditions

- C001-T-006 done.

## Step outline (no production code)

1. Define the value enums of C001-IF-002 §5 with the slice's subtypes and terminal reasons only, plus the unknown fallback.
2. Encode the subtype-to-terminal-reason pairing as a constructor that cannot build an invalid pair.
3. Define system message payloads of §4 and the permission values of §6 with their JSON names.
4. Define diagnostics values of §7 with level and code; no I/O.
5. Doctests and serde round-trip tests for every variant.

## Verification

- `cargo test -p oxigent-protocol`
- `cargo test -p oxigent-protocol --doc`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001)
- [ ] Every public item has a doctest (DOD-G-03)
- [ ] Progress reported
