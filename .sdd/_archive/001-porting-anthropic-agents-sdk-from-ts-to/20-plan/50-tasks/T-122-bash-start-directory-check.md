---
id: "C001-T-122"
title: "Bash tool: start-directory check and the working-directory-gone error"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-052]
implements: [C001-REQ-0531, C001-REQ-0513, C001-REQ-0528]
satisfies_ac: []
verified_by: [C001-TS-0566, C001-TS-0567, C001-TS-0568, C001-TS-0561]
components: [C001-COMP-012, C001-COMP-016]
risk_refs: [C001-RISK-005, C001-RISK-023]
estimate: M
report: { commit: 1779b1d, completed_at: 2026-12-01, notes: "Start-directory check with one notice per result and the not_found error naming W; green in CI" }
---

# C001-T-122 — Bash tool: start-directory check and the working-directory-gone error

## Intent

Before each Bash command, check that the session's current directory still exists: if not, start in
the query's working directory W with the notice `Shell cwd was reset to <dir>`; if W is gone too,
run nothing and return the error result `not_found` naming W. Split from C001-T-052 by the plan
re-review because the check is a separable unit with its own module, test file, test case and
requirement (critic CR-14).

- **Interfaces:** C001-IF-012 §9 "Start-directory check" and "Working directory gone too"; `errors.md` ERR-TOOL-009. Recorded by C001-T-100.
- **Outcomes decided by P-01 (10-spec questions-log):**
  - Start directory gone — deleted by the command (`rm -rf "$PWD"`) or by another process, or replaced by a file: the command starts in W, which becomes the session's current directory, and the result carries the notice once, also when the same command's report resets again (C001-REQ-0531, C001-REQ-0513; Q-bashcwdgone-01, Round 15, "Reset with notice"; C001-TS-0566, C001-TS-0567).
  - Working directory gone too — at the check or at the one new start: the command is not run; the call returns `not_found` (ERR-TOOL-009) naming W, without a notice; the session's current directory stays as it was, the query goes on and the other tools stay usable (C001-REQ-0531; Q-bashwdgone-01, Round 16, "Error, command not run"; C001-TS-0568 and the missing-working-directory row of C001-TS-0561).
- **Readings of open spec minors (`10-spec/90-critic-report.md` CR-38 and CR-39; plan critic CR-17):** C001-REQ-0531 bundles both outcomes (spec CR-38); a split of the requirement adds an ID this task then lists. The self-deleting block of C001-TS-0566 expects bash's `pwd` behaviour after the final directory was deleted (C001-IF-012 §9), so its test runs the command in a child test process whose `SHELL` names bash, as C001-TC-052 does for C001-TS-0561, also on a macOS runner whose `SHELL` is zsh (spec CR-39). A spec fix that changes either reading is raised as a defect against this task's tests.
- **DoD:** C001-DOD-005.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/bash/start_dir.rs` › start-directory check | Before each start and at the one new start: reset to W with the notice, or the `not_found` error result naming W with the command not run (C001-IF-012 §9) |
| modify | `crates/oxigent-tools/src/bash/shell_state.rs` › `ShellState` (created by C001-T-052) | Calls the check through the hook of C001-T-052; merges a start-directory reset and a report reset into one notice per tool result |
| add | `crates/oxigent-tools/tests/bash_start_dir.rs` › tests | C001-TC-104: C001-TS-0566 to C001-TS-0568; the missing-working-directory row of C001-TS-0561 |

## Preconditions

- C001-T-052 done (report file, carry-over table and the start hook).

## Step outline (no production code)

1. Before each start, check that the session's current directory is an existing directory; if not, start in W, make W the current directory and record the notice.
2. If W is gone too, return the `not_found` error result naming W without running the command and without a notice, leaving the current directory unchanged.
3. A start that fails because the directory disappeared after the check gets one new start, handled the same way.
4. Give one notice per tool result when the same command's report also resets (C001-TS-0567).
5. Remove the report file of a call that ends with the working-directory-gone error (C001-REQ-0528).
6. Tests in `bash_start_dir.rs`: C001-TS-0566 (start directory deleted, replaced by a file or deleted by the command itself, the last in a child process with `SHELL` naming bash), C001-TS-0567, C001-TS-0568, and the missing-working-directory row of C001-TS-0561.

## Verification

- `cargo test -p oxigent-tools --test bash_start_dir`
- `cargo test -p oxigent-tools --test bash_state` (still passes)

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows with Git Bash, C001-TS-0561 with its missing-working-directory row (C001-DOD-005)
- [ ] A deleted start directory never makes later Bash calls fail while W exists; a deleted W gives the `not_found` error result naming W and runs no command
- [ ] No directory-report file remains after the working-directory-gone error
- [ ] No `unsafe` code was added (C001-CON-16)
- [ ] Progress reported
