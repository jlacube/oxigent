---
id: "C001-T-054"
title: "Spill files of oversized results and saved images of unsupported media types"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-022, C001-T-031, C001-T-041]
implements: [C001-REQ-0309, C001-REQ-0321, C001-REQ-0324]
satisfies_ac: []
verified_by: [C001-TS-03019, C001-TS-03021, C001-TS-03037, C001-TS-03041, C001-TS-03042, C001-TS-03043, C001-TS-03047, C001-TS-03049, C001-TS-0792]
components: [C001-COMP-004, C001-COMP-007]
risk_refs: []
estimate: M
report: { commit: 9b6ab5e, completed_at: 2026-12-01, notes: "Spill files, saved images and the step 1a read grant; TS-03047 green in grep.rs; CI green on cb66691" }
---

# C001-T-054 — Spill files and saved images

## Intent

Provide the spill directories of C001-IF-010 §7 (persistent under `projects/<key>/spill/<id>/`),
spill tool results above the size limit into a file with a pointer in the result, save tool-result
images of an unsupported media type as files, and let the model read its own spill files through
the Read tool without a prompt. The temporary variant for persistence off is C001-T-071.

- **Interfaces:** C001-IF-010 §7; C001-IF-012 §1; C001-IF-011 §8.
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** C001-TS-03020 and C001-TS-03038 need persistence off and run in C001-TC-072 (C001-T-071, C001-M-05). C001-TS-0792 (from C001-T-043, found in this pass) reads a spill file of the current session and of another session under the decision order of C001-T-043 (step 1a); the spill files exist only with this task, so it runs here with the engine of C001-M-03.
- **DoD:** C001-DOD-003, C001-DOD-007, C001-DOD-022 (owner-only modes).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/spill.rs` › spill directory provider | Persistent mode, owner-only |
| add | `crates/oxigent-core/src/tools/spill.rs` › result spilling and image saving | Size limit, pointer text |
| modify | `crates/oxigent-core/src/permission/dirs.rs` › spill directory read grant | Read-only grant for the session's own spill directory |
| add | `crates/oxigent-core/tests/spill.rs` › tests | Every scenario; C001-TS-0792 with a stub Read tool and the recording permission handler |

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

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-003, C001-DOD-007)
- [ ] Progress reported
