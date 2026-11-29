---
id: "C001-T-069"
title: "Resume: restore conversation, mode, totals and the recorded working directory"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: todo
depends_on: [C001-T-016, C001-T-034, C001-T-042, C001-T-068]
implements: [C001-REQ-0911, C001-REQ-0912, C001-REQ-0913, C001-REQ-0914, C001-REQ-0915, C001-REQ-0916, C001-REQ-0917, C001-REQ-0929, C001-REQ-0930]
satisfies_ac: []
verified_by: [C001-TS-0916, C001-TS-0917, C001-TS-0918, C001-TS-0919, C001-TS-0920, C001-TS-0921, C001-TS-0922, C001-TS-0940, C001-TS-0941, C001-TS-0942, C001-TS-0943, C001-TS-0944, C001-TS-0945]
components: [C001-COMP-007, C001-COMP-003]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-069 — Resume

## Intent

Resume a session into the same transcript: restore history from the last compaction, model,
permission mode (no restored `bypassPermissions` without the opt-in) and usage totals; close a
dangling tool call without rerunning it; take tools, directories and rules from the resuming query;
run in the recorded working directory, warning when the `cwd` option differs and failing when that
directory no longer exists.

- **Interfaces:** C001-IF-001 §10; C001-IF-009; C001-IF-010 §4; `60-architecture/sequences/resume.md`.
- **DoD:** C001-DOD-009, C001-DOD-023 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/restore.rs` › transcript reader and state rebuild | Ignores a partial last line |
| modify | `crates/oxigent-core/src/session/mod.rs` › resumed start | Recorded directory, settings and trust of that directory |
| add | `crates/oxigent-core/tests/resume.rs` › tests | Every scenario |

## Preconditions

- C001-T-016, C001-T-034, C001-T-042 and C001-T-068 done.

## Step outline (no production code)

1. Read records; rebuild history from the last compact boundary (C001-REQ-0912).
2. Restore model and mode (C001-REQ-0913); downgrade a recorded bypass without opt-in to `default` with a warning (C001-REQ-0914); restore totals (C001-REQ-0915).
3. Close a dangling call with an interrupted result, never rerun it (C001-REQ-0917).
4. Use tools, directories and rules of the resuming query (C001-REQ-0916).
5. Switch to the recorded working directory (C001-REQ-0929), warn on a differing `cwd` option (C001-REQ-0930), fail when it is gone; append to the same transcript (C001-REQ-0911).

## Verification

- `cargo test -p oxigent-core --test resume`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-009)
- [ ] Progress reported
