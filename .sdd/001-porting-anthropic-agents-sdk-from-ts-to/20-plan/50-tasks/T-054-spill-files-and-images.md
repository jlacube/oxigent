---
id: "C001-T-054"
title: "Spill files of oversized results and saved images of unsupported media types"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: todo
depends_on: [C001-T-022, C001-T-031, C001-T-041]
implements: [C001-REQ-0309, C001-REQ-0321, C001-REQ-0324]
satisfies_ac: []
verified_by: [C001-TS-03019, C001-TS-03020, C001-TS-03021, C001-TS-03037, C001-TS-03038, C001-TS-03041, C001-TS-03042, C001-TS-03043, C001-TS-03047, C001-TS-03049]
components: [C001-COMP-004, C001-COMP-007]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-054 — Spill files and saved images

## Intent

Provide the spill directories of C001-IF-010 §7 (persistent under `projects/<key>/spill/<id>/`),
spill tool results above the size limit into a file with a pointer in the result, save tool-result
images of an unsupported media type as files, and let the model read its own spill files through
the Read tool without a prompt. The temporary variant for persistence off is C001-T-071.

- **Interfaces:** C001-IF-010 §7; C001-IF-012 §1; C001-IF-011 §8.
- **DoD:** C001-DOD-003, C001-DOD-022 (owner-only modes).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/spill.rs` › spill directory provider | Persistent mode, owner-only |
| add | `crates/oxigent-core/src/tools/spill.rs` › result spilling and image saving | Size limit, pointer text |
| modify | `crates/oxigent-core/src/permission/dirs.rs` › spill directory read grant | Read-only grant for the session's own spill directory |
| add | `crates/oxigent-core/tests/spill.rs` › tests | Every scenario |

## Preconditions

- C001-T-022, C001-T-031 and C001-T-041 done.

## Step outline (no production code)

1. Create the per-session spill directory lazily with owner-only modes.
2. Spill results above the limit and replace them with the pointer of C001-REQ-0321.
3. Save images of unsupported media types and refer to the file (C001-REQ-0309).
4. Grant Read on the session's spill directory (C001-REQ-0324).
5. Switch the Bash spill path of C001-T-051 to this provider.

## Verification

- `cargo test -p oxigent-core --test spill`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-003)
- [ ] Progress reported
