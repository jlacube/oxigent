---
id: "C001-T-007"
title: "Protocol types: result, system, permission and diagnostic values"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: done
depends_on: [C001-T-006]
implements: [C001-REQ-0129, C001-REQ-0130, C001-REQ-0757]
satisfies_ac: []
verified_by: [C001-TC-003, C001-TS-07501, C001-TS-07502]
components: [C001-COMP-001]
risk_refs: []
estimate: M
report: { commit: 2b86789, completed_at: 2026-11-29, notes: "snake_case permission JSON per C001-IF-002 §6; C001-TC-105 added; schema half follows in C001-T-008" }
---

# C001-T-007 — Protocol types: result, system, permission and diagnostic values

## Intent

Complete `oxigent-protocol` with the result message and its value enums (subtypes, terminal
reasons and their pairing), the system messages (init, status, compact boundary, permission mode,
permission denied), the permission values (`PermissionMode`, `PermissionRule`, `PermissionUpdate`
and destinations) and the diagnostic values.

- **Interfaces:** C001-IF-002 §4 to §7; C001-IF-003.
- **JSON form of the permission values (Q-permjson-01, 10-spec questions-log Round 15, "snake_case everywhere"; defect D-001, found by this task):** the spec now defines it. Field names and enum values are snake_case (`tool_name`, `specifier`, `add_rules`, `set_mode`, `project_settings`, `local_settings`, `user_settings`), the update kind is tagged by `type`, and the schemas are the C001-IF-003 `$defs` `RuleBehavior`, `PermissionRule`, `UpdateDestination` and `PermissionUpdate`; the spelling table, the closed value sets and the reading checks are in C001-IF-002 §6, the JSON naming rule in C001-IF-002 conventions; the `mode` of a `set_mode` update keeps the `PermissionMode` spelling of C001-IF-002 §1. The provisional snake_case form already committed is aligned to that table; reference camelCase spellings and `cliArg` are rejected (C001-TS-07502). Parity: the reference spells these values in camelCase (C001-IF-002 §6), recorded for C001-T-099.
- **Scenarios run elsewhere (`60-test-plan.md` §8, critic CR-12):** this task owns the value-level checks of C001-TC-003. C001-TS-01053 and the result rows of C001-TS-01054 run in the C001-T-029 extension of C001-TC-017, the two interrupt rows of C001-TS-01054 in C001-TC-028 (C001-T-030), its key-helper row in C001-TC-049 (C001-T-050), and C001-TS-01055 in the C001-T-095 extension of C001-TC-003, because each needs a running session.
- **DoD:** C001-DOD-001, DOD-G-03.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-protocol/src/result.rs` › `ResultMessage`, `ResultSubtype`, `TerminalReason` | Subtype paired with each terminal reason (C001-IF-002 §5) |
| add | `crates/oxigent-protocol/src/system.rs` › system message variants | Init, status, compact boundary, permission denied, retry; a permission-mode change is reported by the status system message carrying the new mode, with no subtype of its own (Q-modechangemsg-01, 10-spec questions-log Round 19; C001-IF-002 §4) |
| add | `crates/oxigent-protocol/src/permission.rs` › `PermissionMode`, `PermissionRule`, `PermissionUpdate`, `UpdateDestination` | Types and serde form; the rule grammar parser is C001-T-037 |
| add | `crates/oxigent-protocol/src/diagnostic.rs` › `Diagnostic`, `DiagnosticLevel`, `DiagnosticCode` | Codes of errors.md §5 |
| add | `crates/oxigent-protocol/tests/permission_json.rs` › permission JSON tests | C001-TC-105: serde round trip of one update per kind and destination compared as parsed JSON values (C001-TS-07501) and rejection of the texts of C001-TS-07502; C001-T-008 adds the schema-validity assertions |

## Preconditions

- C001-T-006 done.
- D-001 answered in the spec and closed after the G2 re-approval of 2026-11-29: C001-IF-002 §6 and the C001-IF-003 `$defs` (`RuleBehavior`, `PermissionRule`, `UpdateDestination`, `PermissionUpdate`) define the snake_case JSON form (Q-permjson-01, C001-REQ-0757). The implementer moves this task out of `blocked` with `sdd task set`.

## Step outline (no production code)

1. Define the value enums of C001-IF-002 §5 with the slice's subtypes and terminal reasons only, plus the unknown fallback.
2. Encode the subtype-to-terminal-reason pairing as a constructor that cannot build an invalid pair.
3. Define system message payloads of §4 and the permission values of §6 with their JSON names per the spelling table of C001-IF-002 §6: snake_case fields and enum values, `type` as the tag of the update kind, closed value sets (an unknown `type`, behaviour or destination fails deserialisation), a `PermissionRule` read through the same checks as its text form (tool-name production, non-empty `specifier`), and a directory that is not valid Unicode failing serialisation.
4. Define diagnostics values of §7 with level and code; no I/O.
5. Doctests and serde round-trip tests for every variant.
6. Write `permission_json.rs` (C001-TC-105): C001-TS-07501 round-trips each update kind and destination through its snake_case JSON; C001-TS-07502 rejects the reference camelCase spellings, `cliArg`, an empty specifier and an unknown behaviour.

## Verification

- `cargo test -p oxigent-protocol`
- `cargo test -p oxigent-protocol --doc`
- `cargo test -p oxigent-protocol --test permission_json`

## Done when

- [ ] C001-TS-07501 and C001-TS-07502 pass on Linux, macOS and Windows, the schema-validity half of C001-TS-07501 with C001-T-008, and the value-level checks of C001-TC-003 pass: each subtype and terminal reason of C001-IF-002 §5 has its own variant and serialised name, and the pairings of its table hold (C001-DOD-001)
- [ ] The permission values serialise to the snake_case form of C001-IF-002 §6 and reject every reference camelCase spelling
- [ ] Every public item has a doctest (DOD-G-03)
- [ ] Progress reported
