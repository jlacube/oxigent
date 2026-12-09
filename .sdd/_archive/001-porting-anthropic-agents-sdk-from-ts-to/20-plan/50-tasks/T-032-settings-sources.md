---
id: "C001-T-032"
title: "Settings sources and file loading"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-018, C001-T-031, C001-T-045]
implements: [C001-REQ-0801, C001-REQ-0802, C001-REQ-0803, C001-REQ-0804, C001-REQ-0805, C001-REQ-0806, C001-REQ-0807, C001-REQ-0809, C001-REQ-0819]
satisfies_ac: []
verified_by: [C001-TS-0810, C001-TC-030]
components: [C001-COMP-006]
risk_refs: []
estimate: S
report: { commit: bade31d, completed_at: 2026-11-30, notes: "settings sources mapped to files, read-only layer loading, missing file empty, Claude Code files never named; prepare on a blocking thread; TS-0810 green; CI green" }
---

# C001-T-032 — Settings sources and file loading

## Intent

Load the settings layers selected by the settings-sources option: the user file in the storage
directory, the project `.claude/settings.json`, the local `.claude/settings.local.json` plus the
own saved-permission file of the project; no file without a listed source; a missing file is an
empty layer; Claude Code's user-level and managed-policy files are never read, and no Claude Code
file is ever written.

- **Interfaces:** C001-IF-007; C001-IF-010 §2, §8; C001-IF-001 §9.
- **Order inside C001-M-03 (ordering gap found by the test designer; `60-test-plan.md` §8 rule 3):** the source scenarios observe permission outcomes ("the call is denied", "the callback is asked", "the call runs silently") through stand-in tools, which need the permission engine of C001-T-043 and the callback of C001-T-045. This task therefore depends on C001-T-045, so the settings, trust and sensitive-key tasks C001-T-032 to C001-T-036 run after the permission tasks C001-T-037 to C001-T-045; the edge gives the settings tasks after it (C001-T-033 to C001-T-036) the engine and the callback for their permission-outcome scenarios. Neither line depends on the other otherwise.
- **Scenarios run elsewhere:** C001-TS-0823 needs the CLI app (C001-TC-088, C001-T-086, C001-M-06); C001-TS-0824 saves a "local" permission update, so it runs in C001-T-046. C001-TS-0802 to C001-TS-0807 need the merge of C001-T-034 and run in the C001-T-035 extension of C001-TC-030; C001-TS-0801 also needs the trusted-folder keys applied (C001-REQ-0824) and runs in the C001-T-036 extension (`60-test-plan.md` §8, critic CR-19).
- **Size:** S: one scenario and module-level checks; the scenario work moves to C001-T-035 and C001-T-036 (`60-test-plan.md` §11 items 51 and 63).
- **DoD:** C001-DOD-008.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/settings/sources.rs` › source enumeration and file paths | User, project, local, saved permissions |
| add | `crates/oxigent-core/src/settings/load.rs` › layer loading | Raw JSON per layer, missing file empty |
| add | `crates/oxigent/src/options.rs` › settings-sources setter | Public option, empty by default |
| add | `crates/oxigent-core/tests/settings_sources.rs` › tests | Module level: the file path of each source for the default and a configured storage directory, the raw JSON per layer, a missing file as an empty layer, Claude Code files never opened and never written; C001-TS-0810. C001-T-035 and C001-T-036 add the other scenarios of C001-TC-030 to the same file |

## Preconditions

- C001-T-018, C001-T-031 and C001-T-045 done (through C001-T-045 the permission engine of C001-T-043 and its rule, mode and working-directory stages).

## Step outline (no production code)

1. Map each source to its files per C001-IF-010 §2 and §8; the saved-permission file belongs to the local source (C001-REQ-0806).
2. Load nothing when no source is listed (C001-REQ-0802); a missing file yields an empty layer (C001-REQ-0809).
3. Never open Claude Code's user-level or managed-policy files (C001-REQ-0807); open project files read-only (C001-REQ-0819).
4. Read files in `spawn_blocking`; tests watch file access through a temporary home and read-only fixture files.

## Verification

- `cargo test -p oxigent-core --test settings_sources`

## Done when

- [ ] C001-TS-0810 and the module-level part of C001-TC-030 pass on Linux, macOS and Windows: each selection of sources yields exactly the files of C001-REQ-0801 to C001-REQ-0806, the saved-permission file with the local source only, each loaded layer holds the raw JSON of its file, a missing file gives an empty layer without a warning, and a file-open probe records no open of the Claude Code files of C001-TS-0807; C001-TS-0801 to C001-TS-0807 count through the C001-T-035 and C001-T-036 extensions of C001-TC-030 (C001-DOD-008)
- [ ] Progress reported
