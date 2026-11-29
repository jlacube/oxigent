---
id: "C001-T-052"
title: "Bash tool: start-up files, working-directory carry-over and path forms"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: todo
depends_on: [C001-T-041, C001-T-051, C001-T-100]
implements: [C001-REQ-0508, C001-REQ-0509, C001-REQ-0510, C001-REQ-0511, C001-REQ-0512, C001-REQ-0513, C001-REQ-0525]
satisfies_ac: []
verified_by: [C001-TS-0514, C001-TS-0515, C001-TS-0516, C001-TS-0517, C001-TS-0518, C001-TS-0519, C001-TS-0521, C001-TS-0522, C001-TS-0523, C001-TS-0524, C001-TS-0547, C001-TS-0548, C001-TS-0549, C001-TS-0550]
components: [C001-COMP-012, C001-COMP-016]
risk_refs: [C001-RISK-005, C001-RISK-023]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-052 — Bash tool: start-up files, working-directory carry-over and path forms

## Intent

Make start-up file definitions available, start commands in the query's working directory, carry a
directory change over after success but not after failure, reset the directory when a command
leaves the workspace and report the reset, and treat Windows and Git Bash path forms as one
directory.

- **Interfaces:** C001-IF-012 §9 (shell epilogue writing `pwd -P`), as revised by C001-T-100.
- **Decision (Q-bashcwd-01, questions-log Round 4):** the epilogue writes `pwd -P` to a per-command temporary file whose path the runner passes in an environment variable, instead of file descriptor 3. The mechanism needs no `unsafe` code (C001-CON-16), works with Git Bash on Windows and adds no dependency. C001-T-100 records it in C001-IF-012 §9.
- **Oracle:** C001-TS-0520 runs in C001-T-096.
- **DoD:** C001-DOD-005.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/bash/shell_state.rs` › `ShellState` | Current directory of the next command |
| add | `crates/oxigent-tools/src/bash/epilogue.rs` › directory report file | Per-command temporary file, path in an environment variable (Q-bashcwd-01); created before the start, read after the exit, removed in every outcome |
| add | `crates/oxigent-tools/src/bash/paths.rs` › path-form mapping | `C:\x` and `/c/x` as one directory |
| add | `crates/oxigent-tools/tests/bash_state.rs` › tests | Every scenario, `@case-insensitive-fs` case on Windows and macOS |

## Preconditions

- C001-T-041 and C001-T-051 done.
- C001-T-100 done: C001-IF-012 §9 records the temporary-file mechanism and the O-1 outcome; C001-IF-001 §11 names the variable; the new CAP-05 scenarios are added to `verified_by` by the planner.

## Step outline (no production code)

1. Source start-up file definitions per C001-REQ-0508 in the command prologue.
2. Start the first command in the working directory (C001-REQ-0509).
3. Create a per-command temporary file in the query's spill or temporary directory with owner-only access, pass its path to the shell in the environment variable that C001-IF-001 §11 names, and have the epilogue write `pwd -P` to it. After the exit, read it. The outcome when no report is written (command ended before the epilogue, ended with `exit`, or deleted or emptied the file) is open sub-case O-1, decided by P-01 in C001-T-100: implement exactly the outcome C001-IF-012 §9 then records, and choose the epilogue form (plain epilogue or an `EXIT` trap) only to produce that outcome. Carry the directory over after exit code 0 only (C001-REQ-0510, C001-REQ-0511). Remove the file after success, failure, timeout and termination.
4. Reset to the primary working directory when the final directory is outside the working directories, comparing under the case rule, and report the reset in the result (C001-REQ-0512, C001-REQ-0513).
5. Map Windows and Git Bash path forms before comparing (C001-REQ-0525).

## Verification

- `cargo test -p oxigent-tools --test bash_state`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows with Git Bash (C001-DOD-005)
- [ ] No `unsafe` code was added (C001-CON-16)
- [ ] No directory-report file remains after success, failure, timeout or termination
- [ ] Progress reported
