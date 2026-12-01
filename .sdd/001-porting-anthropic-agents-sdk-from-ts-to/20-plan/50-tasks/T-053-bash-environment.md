---
id: "C001-T-053"
title: "Bash tool: environment overlay and env-entry validation"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-034, C001-T-051]
implements: [C001-REQ-0514, C001-REQ-0515, C001-REQ-0516, C001-REQ-0517, C001-REQ-0526]
satisfies_ac: []
verified_by: [C001-TS-0525, C001-TS-0526, C001-TS-0527, C001-TS-0528, C001-TS-0529, C001-TS-0531, C001-TS-0532, C001-TS-0533, C001-TS-0553, C001-TS-0554, C001-TS-0555, C001-TS-0556, C001-TS-0856, C001-TS-0857, C001-TS-0818, C001-TS-0820]
components: [C001-COMP-012, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: 2d33f8c, completed_at: 2026-12-01, notes: "Per-command env overlay, env inputs routed per IF-001 §11, Bash tool in facade when selected; green in CI on Linux, macOS, Windows" }
---

# C001-T-053 — Bash tool: environment overlay and env-entry validation

## Intent

Give each command the inherited environment overlaid by the configured `env` option and settings
key, remove a variable through an empty entry, start from an empty environment on request, keep no
environment change between commands, and reject env entries that no process can receive.

- **Interfaces:** C001-IF-001 §11; C001-IF-012 §9.
- **One exception to the overlay (C001-REQ-0529, recorded by C001-T-100):** the directory report variable `OXIGENT_CWD_FILE` is set by C001-T-052 after this overlay, so an `env` entry naming it has no effect on the command. This task exposes the overlay so that C001-T-052 can apply the exception last; it does not implement the report file.
- **Settings scenarios (`60-test-plan.md` §8 rule 3, critic CR-12):** C001-TS-0818 and C001-TS-0820 (from C001-T-034, C001-TC-053) observe the Bash environment through a Bash tool result, so they run here. C001-TS-0530 needs the session transcript and runs in C001-TC-068 (C001-T-067, C001-M-05).
- **DoD:** C001-DOD-005, C001-DOD-008, C001-DOD-016 (env values are secrets).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/bash/env.rs` › per-command environment | Overlay, removal, empty start |
| modify | `crates/oxigent/src/options.rs` › env validation | Name empty, `=` or NUL, NUL in value: typed error naming the variable only |
| add | `crates/oxigent-tools/tests/bash_env.rs` › tests | Every scenario except C001-TS-0856 and C001-TS-0857; C001-TS-0818 and C001-TS-0820 with the `env` settings key |
| add | `crates/oxigent-it/tests/reload_bash.rs` › tests | Extension of C001-TC-045: C001-TS-0856 and C001-TS-0857 as written, with their Bash calls, over the recording proxy of C001-T-047 (`60-test-plan.md` §8, §11 items 5 and 7) |

## Preconditions

- C001-T-034 and C001-T-051 done.

## Step outline (no production code)

1. Build each command's environment from the session environment and the `env` option (C001-REQ-0515); empty entries remove (C001-REQ-0516); the empty-start option clears inherited values (C001-REQ-0517).
2. Build it afresh per command so no change persists (C001-REQ-0514).
3. Validate entries at options validation (C001-REQ-0526).
4. Extend C001-TC-045 with the Bash-output steps of C001-TS-0856 and C001-TS-0857: run both scenarios in full against the turn-start reload of C001-T-047, so the Bash environment shows its query-start values after a reload (C001-REQ-0515, C001-REQ-0836).

## Verification

- `cargo test -p oxigent-tools --test bash_env`
- `cargo test -p oxigent-it --test reload_bash`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows with Git Bash (C001-DOD-005, C001-DOD-008)
- [ ] `cargo test -p oxigent-it --test reload_bash` passes on Linux, macOS and Windows: C001-TS-0856 and C001-TS-0857 pass in full, Bash-output steps included, so the Bash environment keeps its query-start values after a turn-start reload (the steps C001-T-047 leaves out)
- [ ] Progress reported
