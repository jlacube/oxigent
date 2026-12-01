---
id: "C001-T-052"
title: "Bash tool: start-up files, working-directory carry-over and path forms"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-041, C001-T-051, C001-T-053, C001-T-100]
implements: [C001-REQ-0508, C001-REQ-0509, C001-REQ-0510, C001-REQ-0511, C001-REQ-0512, C001-REQ-0513, C001-REQ-0525, C001-REQ-0527, C001-REQ-0528, C001-REQ-0529, C001-REQ-0530]
satisfies_ac: []
verified_by: [C001-TS-0514, C001-TS-0515, C001-TS-0516, C001-TS-0517, C001-TS-0518, C001-TS-0519, C001-TS-0521, C001-TS-0522, C001-TS-0523, C001-TS-0524, C001-TS-0547, C001-TS-0548, C001-TS-0549, C001-TS-0550, C001-TS-0557, C001-TS-0558, C001-TS-0559, C001-TS-0560, C001-TS-0561, C001-TS-0562, C001-TS-0563, C001-TS-0565, C001-TS-0569]
components: [C001-COMP-012, C001-COMP-016]
risk_refs: [C001-RISK-005, C001-RISK-023]
estimate: L
report: { commit: 9c8af4e, completed_at: 2026-12-01, notes: "Prelude, report-file epilogue, carry-over table and path forms; 21 scenarios green on Linux, macOS, Windows (fix 65fae57)" }
---

# C001-T-052 — Bash tool: start-up files, working-directory carry-over and path forms

## Intent

Make start-up file definitions available, start commands in the query's working directory, learn
each command's final directory from its own directory report file, carry a directory change over
after success but not after failure, keep the start directory when no report was written, reset the
directory with a notice when the report leaves the workspace or is not a valid directory, remove the
report file of every call, and treat Windows and Git Bash path forms as one directory. The
start-directory check before each command (C001-REQ-0531) is split into C001-T-122, which depends on
this task (critic CR-14).

- **Interfaces:** C001-IF-012 §9 "Execution", "Start-directory check", "Working directory gone too", "Epilogue" (`builtin pwd -P` on Linux and macOS, `builtin pwd -W` on Windows, critic CR-25 and CR-36), "Directory report file" steps 1 to 6 and "Directory carry-over" table; C001-IF-001 §11 (variable `OXIGENT_CWD_FILE`); `errors.md` ERR-TOOL-009. All recorded by C001-T-100.
- **Mechanism (Q-bashcwd-01, 20-plan Round 4; C001-REQ-0510):** a per-command report file replaces file descriptor 3. It needs no `unsafe` code (C001-CON-16), works with Git Bash on Windows and adds no dependency.
- **Outcomes decided by P-01 (10-spec questions-log):**
  - No report — file missing or empty, or a call the runtime terminated: the next command starts where this one started, no notice, whatever the exit code (C001-REQ-0527; O-1, Q-bashcwdnone-01, Round 11, "Unchanged, no notice"; the row "cd sub && exit 0" of C001-TS-0519).
  - Bad report — content that does not name an existing directory by an absolute path, or a path that holds no regular file (a directory, a symbolic link, a FIFO; inspected without following links and read without blocking, critic CR-27): reset to the working directory with the notice `Shell cwd was reset to <dir>`, whatever the exit code (C001-REQ-0512, C001-REQ-0513; Q-bashcwdbad-01, Round 13, "Reset with notice").
  - Start directory gone and working directory gone too (C001-REQ-0531; Q-bashcwdgone-01, Round 15; Q-bashwdgone-01, Round 16): built by C001-T-122. C001-TS-0561 names a failed spawn of the selected shell, not a missing start directory, as the "fails to start" trigger; this task runs its rows except the missing-working-directory row, which C001-T-122 runs (rule 4 of `60-test-plan.md` §8).
- **Readings of open spec minors (`10-spec/90-critic-report.md` CR-36 and CR-37; plan critic CR-17):** a mount-form report that the command writes itself is a bad report, as C001-IF-012 §9 states (C001-TS-0569); spec CR-37 flags the wording of C001-REQ-0525 against it, and this task implements the C001-IF-012 §9 reading. For the unset row of C001-TS-0557 the test also asserts that standard error holds no epilogue line, the C001-IF-012 §9 reading of the epilogue (spec CR-36, scenario part). A spec fix that changes either reading is raised as a defect against this task's tests.
- **Variable protection (C001-REQ-0529):** `OXIGENT_CWD_FILE` is set after the environment overlay of C001-T-053, so no host value, `env` option, `env` settings entry or `env_unset` entry redirects or removes it (C001-TS-0562); this task depends on C001-T-053 for that overlay.
- **Oracle:** C001-TS-0520 runs in C001-T-096.
- **DoD:** C001-DOD-005.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/bash/shell_state.rs` › `ShellState` | Current directory of the next command; outcome table of C001-IF-012 §9 "Directory carry-over" |
| add | `crates/oxigent-tools/src/bash/epilogue.rs` › directory report file | Created exclusively in `std::env::temp_dir()` as `oxigent-cwd-<UUID v4>` (mode `0600` on Unix), path in `OXIGENT_CWD_FILE` set after the overlay, read after the group or job is empty without following links and capped at 131 074 bytes, deleted in every outcome (C001-IF-012 §9 steps 1 to 6) |
| add | `crates/oxigent-tools/src/bash/paths.rs` › path-form mapping | `C:\x` and `/c/x` as one directory |
| add | `crates/oxigent-tools/tests/bash_state.rs` › tests | C001-TC-052 scenarios except the missing-working-directory row of C001-TS-0561, `@case-insensitive-fs` case on Windows and macOS |

## Preconditions

- C001-T-041, C001-T-051 and C001-T-053 done.
- C001-T-100 done: C001-IF-012 §9, C001-IF-001 §11 and C001-REQ-0510 to C001-REQ-0513 and C001-REQ-0527 to C001-REQ-0530 record the mechanism and the decided outcomes.

## Step outline (no production code)

1. Source start-up file definitions per C001-REQ-0508 in the command prologue.
2. Start the first command in the working directory (C001-REQ-0509).
3. Leave a hook before each start for the start-directory check of C001-T-122; this task starts each command in the session's current directory.
4. Create the command's report file per C001-IF-012 §9 step 1 and pass its path in `OXIGENT_CWD_FILE` after the overlay (step 2, C001-REQ-0529); the epilogue writes `builtin pwd -P` to it on Linux and macOS and `builtin pwd -W` on Windows. Verify `pwd -W` on the Windows runner with the pinned Git for Windows; if it is not available there, use the `cygpath -m` form that C001-IF-012 §9 names.
5. When the process group or job is empty, give the call exactly one outcome in the order of §9 step 3: no report (runtime-terminated call; missing or zero-byte file), directory report, or bad report. Inspect the report path without following links and read it without blocking; a path that holds no regular file is a bad report (C001-TS-0565).
6. Apply the carry-over table: a directory report inside the working directories carries over after exit code 0 only (C001-REQ-0510, C001-REQ-0511); a directory report outside every working directory, compared on physical paths under the case rule, or a bad report resets to the working directory and appends the notice (C001-REQ-0512, C001-REQ-0513), at most once per tool result (C001-T-122 merges it with a start-directory reset, C001-TS-0567); no report keeps the start directory without a notice (C001-REQ-0527).
7. Delete the file in every outcome before reporting the call as ended, a failed start included, ignoring a failed deletion (C001-REQ-0528).
8. Map Windows and Git Bash path forms before comparing (C001-REQ-0525); a mount-form report that the command writes itself is a bad report (C001-TS-0569).
9. Tests in `bash_state.rs` (C001-TC-052): C001-TS-0557 and C001-TS-0558 (no report: `exit`, deleted or emptied file, timeout, interrupt), C001-TS-0559 and C001-TS-0560 (bad reports and reports the command writes itself), C001-TS-0561 (no file left; "fails to start" by a failed shell spawn; its missing-working-directory row is C001-T-122's), C001-TS-0562 (`env` inputs cannot redirect), C001-TS-0563 (two sessions at the same time), C001-TS-0565 (report path holding a directory, links or a FIFO, each call ending within its timeout), C001-TS-0569 (W under `%TEMP%` on Windows), plus the "cd sub && exit 0" row of C001-TS-0519.

## Verification

- `cargo test -p oxigent-tools --test bash_state`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows with Git Bash, C001-TS-0561 without its missing-working-directory row (C001-DOD-005)
- [ ] No `unsafe` code was added (C001-CON-16)
- [ ] No directory-report file remains after success, failure, timeout, interrupt, cancellation or a failed spawn
- [ ] Progress reported
