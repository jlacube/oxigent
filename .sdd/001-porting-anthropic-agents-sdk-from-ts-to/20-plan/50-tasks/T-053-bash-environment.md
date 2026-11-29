---
id: "C001-T-053"
title: "Bash tool: environment overlay and env-entry validation"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: todo
depends_on: [C001-T-034, C001-T-051]
implements: [C001-REQ-0514, C001-REQ-0515, C001-REQ-0516, C001-REQ-0517, C001-REQ-0526]
satisfies_ac: []
verified_by: [C001-TS-0525, C001-TS-0526, C001-TS-0527, C001-TS-0528, C001-TS-0529, C001-TS-0530, C001-TS-0531, C001-TS-0532, C001-TS-0533, C001-TS-0553, C001-TS-0554, C001-TS-0555, C001-TS-0556]
components: [C001-COMP-012, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-053 — Bash tool: environment overlay and env-entry validation

## Intent

Give each command the inherited environment overlaid by the configured `env` option and settings
key, remove a variable through an empty entry, start from an empty environment on request, keep no
environment change between commands, and reject env entries that no process can receive.

- **Interfaces:** C001-IF-001 §11; C001-IF-012 §9.
- **DoD:** C001-DOD-005, C001-DOD-016 (env values are secrets).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/bash/env.rs` › per-command environment | Overlay, removal, empty start |
| modify | `crates/oxigent/src/options.rs` › env validation | Name empty, `=` or NUL, NUL in value: typed error naming the variable only |
| add | `crates/oxigent-tools/tests/bash_env.rs` › tests | Every scenario |

## Preconditions

- C001-T-034 and C001-T-051 done.

## Step outline (no production code)

1. Build each command's environment from the session environment and the `env` option (C001-REQ-0515); empty entries remove (C001-REQ-0516); the empty-start option clears inherited values (C001-REQ-0517).
2. Build it afresh per command so no change persists (C001-REQ-0514).
3. Validate entries at options validation (C001-REQ-0526).

## Verification

- `cargo test -p oxigent-tools --test bash_env`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows with Git Bash (C001-DOD-005)
- [ ] Progress reported
