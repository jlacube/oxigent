---
id: "C001-T-048"
title: "Shell location: bash or zsh, Git Bash on Windows, never the WSL launcher"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: todo
depends_on: [C001-T-001, C001-T-018]
implements: [C001-REQ-0507, C001-REQ-0519, C001-REQ-0520, C001-REQ-0521, C001-REQ-0522, C001-REQ-0523, C001-REQ-0524]
satisfies_ac: []
verified_by: [C001-TS-0513, C001-TS-0536, C001-TS-0537, C001-TS-0538, C001-TS-0539, C001-TS-0540, C001-TS-0541, C001-TS-0542, C001-TS-0543, C001-TS-0544, C001-TS-0545, C001-TS-0546, C001-TS-0552]
components: [C001-COMP-016]
risk_refs: [C001-RISK-005]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-048 — Shell location

## Intent

Locate the shell of the process runner: bash or zsh on Linux and macOS by the rule of
C001-REQ-0507; Git Bash on Windows from the configured path or the documented search, never the WSL
launcher; a missing shell is the typed shell-not-found error; a query start on Windows without Git
Bash emits the warning naming the option.

- **Interfaces:** C001-IF-012 §9; C001-IF-001 §11; errors.md (shell-not-found).
- **DoD:** C001-DOD-005, C001-DOD-030 (Windows job without Git Bash).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/process/shell.rs` › shell locator | Per-OS rules, cached per session |
| add | `crates/oxigent/src/options.rs` › Git Bash path option | Public option of C001-IF-001 §11 |
| add | `crates/oxigent-core/tests/shell_location.rs` › tests | `windows-no-gitbash` tagged cases run in the job without Git Bash |

## Preconditions

- C001-T-001 and C001-T-018 done.

## Step outline (no production code)

1. Unix: choose bash or zsh per C001-REQ-0507 from `SHELL` and `PATH`.
2. Windows: use the configured path when it names a `bash.exe` (C001-REQ-0520); else search the Git for Windows locations (C001-REQ-0521); reject `System32\bash.exe` and any WSL launcher (C001-REQ-0522).
3. Return the typed shell-not-found error naming what was tried (C001-REQ-0523).
4. Emit the start warning when the Bash tool is available and no Git Bash is found (C001-REQ-0524).

## Verification

- `cargo test -p oxigent-core --test shell_location`
- CI job `test-windows-no-gitbash` runs the tagged cases

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows, tagged ones in the job without Git Bash (C001-DOD-005)
- [ ] Progress reported
