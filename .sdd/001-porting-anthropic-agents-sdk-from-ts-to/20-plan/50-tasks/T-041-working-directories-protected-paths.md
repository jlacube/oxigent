---
id: "C001-T-041"
title: "Working directories, protected paths and outside-access blocks"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-038]
implements: [C001-REQ-0739, C001-REQ-0740, C001-REQ-0741, C001-REQ-0742, C001-REQ-0743, C001-REQ-0744, C001-REQ-0745, C001-REQ-0746]
satisfies_ac: []
verified_by: [C001-TC-039]
components: [C001-COMP-005]
risk_refs: []
estimate: M
report: { commit: 03b95b6, completed_at: 2026-11-30, notes: "layered working dirs in both forms, protected paths under the case rule, outside-access blocks, Read rules on search paths; module-level TC-039; CI green" }
---

# C001-T-041 — Working directories, protected paths and outside-access blocks

## Intent

Keep the working directories per layer (primary plus added), approve read-only file tools inside
them, require approval for writes to the protected paths of C001-IF-011 §6 under the case rule,
grant added directories file access only, apply `blockReadsOutside` and `blockWritesOutside`, and
apply Read rules to Glob and Grep search directories.

- **Interfaces:** C001-IF-011 §6, §8; C001-IF-010 §8.
- **Scenarios run elsewhere (ordering gap found by the test designer; `60-test-plan.md` §8):** the working-directory scenarios end in a permission outcome, and some need settings files, workspace trust or add-directories updates; the engine (C001-T-043), the callback (C001-T-045), trust (C001-T-035) and updates (C001-T-046) all come after this task. C001-TS-0752 to C001-TS-0757, C001-TS-0759 to C001-TS-0761 and C001-TS-0787 therefore run as written in C001-T-120 (permission scenarios, batch 2); C001-TS-0758 needs project context from CLAUDE.md files (C001-TC-074, C001-T-073, C001-M-05). This task owns the module-level part of C001-TC-039: containment, protected names under the case rule and the outside-access blocks per example row.
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/dirs.rs` › working directories | Layered, both path forms |
| add | `crates/oxigent-core/src/permission/protected.rs` › protected path list | Storage directory, `.claude`, `.git`, shell start-up files; case rule |
| add | `crates/oxigent-core/tests/working_dirs.rs` › tests | Module level: decision per example row of C001-TC-039; C001-T-120 adds the scenarios as written, with stub Read, Write, Edit, Glob, Grep and Bash tools, to the same file |

## Preconditions

- C001-T-038 done.

## Step outline (no production code)

1. Hold working directories per layer and evaluate containment in both path forms (C001-REQ-0739).
2. Approve read-only file tools inside (C001-REQ-0740); added directories grant file access, not settings or context (C001-REQ-0743).
3. Require approval for protected-path writes, names compared under the case rule (C001-REQ-0741, C001-REQ-0742).
4. Apply the two outside-access blocks (C001-REQ-0744, C001-REQ-0745) and Read rules on Glob and Grep directories (C001-REQ-0746).

## Verification

- `cargo test -p oxigent-core --test working_dirs`

## Done when

- [ ] The module-level part of C001-TC-039 passes on Linux, macOS and Windows, the case-tagged rows on their platforms; its scenarios count through C001-T-120 and C001-TC-074 (C001-DOD-007)
- [ ] Progress reported
