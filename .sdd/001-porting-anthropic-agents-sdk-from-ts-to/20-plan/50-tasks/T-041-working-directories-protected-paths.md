---
id: "C001-T-041"
title: "Working directories, protected paths and outside-access blocks"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: todo
depends_on: [C001-T-038]
implements: [C001-REQ-0739, C001-REQ-0740, C001-REQ-0741, C001-REQ-0742, C001-REQ-0743, C001-REQ-0744, C001-REQ-0745, C001-REQ-0746]
satisfies_ac: []
verified_by: [C001-TS-0752, C001-TS-0753, C001-TS-0754, C001-TS-0755, C001-TS-0756, C001-TS-0757, C001-TS-0758, C001-TS-0759, C001-TS-0760, C001-TS-0761, C001-TS-0787]
components: [C001-COMP-005]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-041 — Working directories, protected paths and outside-access blocks

## Intent

Keep the working directories per layer (primary plus added), approve read-only file tools inside
them, require approval for writes to the protected paths of C001-IF-011 §6 under the case rule,
grant added directories file access only, apply `blockReadsOutside` and `blockWritesOutside`, and
apply Read rules to Glob and Grep search directories.

- **Interfaces:** C001-IF-011 §6, §8; C001-IF-010 §8.
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/dirs.rs` › working directories | Layered, both path forms |
| add | `crates/oxigent-core/src/permission/protected.rs` › protected path list | Storage directory, `.claude`, `.git`, shell start-up files; case rule |
| add | `crates/oxigent-core/tests/working_dirs.rs` › tests | Every scenario |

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

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-007)
- [ ] Progress reported
