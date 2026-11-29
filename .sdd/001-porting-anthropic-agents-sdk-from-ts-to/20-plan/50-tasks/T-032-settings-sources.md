---
id: "C001-T-032"
title: "Settings sources and file loading"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: todo
depends_on: [C001-T-018, C001-T-031]
implements: [C001-REQ-0801, C001-REQ-0802, C001-REQ-0803, C001-REQ-0804, C001-REQ-0805, C001-REQ-0806, C001-REQ-0807, C001-REQ-0809, C001-REQ-0819]
satisfies_ac: []
verified_by: [C001-TS-0801, C001-TS-0802, C001-TS-0803, C001-TS-0804, C001-TS-0805, C001-TS-0806, C001-TS-0807, C001-TS-0810, C001-TS-0823, C001-TS-0824]
components: [C001-COMP-006]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-032 — Settings sources and file loading

## Intent

Load the settings layers selected by the settings-sources option: the user file in the storage
directory, the project `.claude/settings.json`, the local `.claude/settings.local.json` plus the
own saved-permission file of the project; no file without a listed source; a missing file is an
empty layer; Claude Code's user-level and managed-policy files are never read, and no Claude Code
file is ever written.

- **Interfaces:** C001-IF-007; C001-IF-010 §2, §8; C001-IF-001 §9.
- **DoD:** C001-DOD-008.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/settings/sources.rs` › source enumeration and file paths | User, project, local, saved permissions |
| add | `crates/oxigent-core/src/settings/load.rs` › layer loading | Raw JSON per layer, missing file empty |
| add | `crates/oxigent/src/options.rs` › settings-sources setter | Public option, empty by default |
| add | `crates/oxigent-core/tests/settings_sources.rs` › tests | Every source scenario, write-protection check on Claude Code files |

## Preconditions

- C001-T-018 and C001-T-031 done.

## Step outline (no production code)

1. Map each source to its files per C001-IF-010 §2 and §8; the saved-permission file belongs to the local source (C001-REQ-0806).
2. Load nothing when no source is listed (C001-REQ-0802); a missing file yields an empty layer (C001-REQ-0809).
3. Never open Claude Code's user-level or managed-policy files (C001-REQ-0807); open project files read-only (C001-REQ-0819).
4. Read files in `spawn_blocking`; tests watch file access through a temporary home and read-only fixture files.

## Verification

- `cargo test -p oxigent-core --test settings_sources`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-008)
- [ ] Progress reported
