---
id: "C001-T-048"
title: "Shell location: bash or zsh, Git Bash on Windows, never the WSL launcher"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-001, C001-T-018, C001-T-100]
implements: [C001-REQ-0507, C001-REQ-0519, C001-REQ-0520, C001-REQ-0521, C001-REQ-0522, C001-REQ-0523, C001-REQ-0524]
satisfies_ac: []
verified_by: [C001-TS-0513, C001-TS-0536, C001-TS-0537, C001-TS-0538, C001-TS-0539, C001-TS-0540, C001-TS-0541, C001-TS-0542, C001-TS-0543, C001-TS-0544, C001-TS-0545, C001-TS-0546, C001-TS-0552, C001-TS-0564]
components: [C001-COMP-016]
risk_refs: [C001-RISK-005]
estimate: L
report: { commit: cbef146, completed_at: 2026-12-01, notes: "Shell locator per platform, Git Bash warning; win-nogb job hides Git; green in CI (fixes d53d53a, 13abf5c, d8d24a5)" }
---

# C001-T-048 — Shell location

## Intent

Locate the shell of the process runner: bash or zsh on Linux and macOS by the rule of
C001-REQ-0507; Git Bash on Windows from the configured path or the documented search, never the WSL
launcher or its app-execution alias; a missing shell is the typed shell-not-found error; a query
start on Windows without Git Bash emits the warning naming the option.

- **Interfaces:** C001-IF-012 §9 "Shell" (excluded `%SystemRoot%\System32` and `%LOCALAPPDATA%\Microsoft\WindowsApps`, compared on the absolute and, when canonicalisation succeeds, the canonical path under the case rule), "Shell not found"; C001-IF-001 §11; errors.md ERR-TOOL-001.
- **WSL app-execution alias (C001-REQ-0522, C001-REQ-0523, C001-REQ-0520 as revised; Q-wslalias-01, 10-spec questions-log Round 12, "Ban the alias too"):** the `bash.exe` under `%LOCALAPPDATA%\Microsoft\WindowsApps`, which the `windows-latest` image ships (found by C001-T-002), is excluded like the WSL launcher; a configured Git Bash path naming either gives the shell-not-found result naming that path (C001-TS-0564). Discovery does not reach the alias.
- **DoD:** C001-DOD-005, C001-DOD-030 (Windows job without Git Bash).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/process/shell.rs` › shell locator | Per-OS rules, cached per session |
| add | `crates/oxigent/src/options.rs` › Git Bash path option | Public option of C001-IF-001 §11 |
| add | `crates/oxigent-core/tests/shell_location.rs` › tests | `windows-no-gitbash` tagged cases run in the job without Git Bash |

## Preconditions

- C001-T-001 and C001-T-018 done.
- C001-T-100 done: C001-REQ-0522 and C001-IF-012 §9 name the app-execution alias.

## Step outline (no production code)

1. Unix: choose bash or zsh per C001-REQ-0507 from `SHELL` and `PATH`.
2. Windows: use the configured path when it names an existing `bash.exe` that is not excluded (C001-REQ-0520); else search the Git for Windows locations (C001-REQ-0521); exclude the `bash.exe` of `%SystemRoot%\System32` and of `%LOCALAPPDATA%\Microsoft\WindowsApps` by the comparison of C001-IF-012 §9 (C001-REQ-0522).
3. Return the typed shell-not-found error naming what was tried; with a configured path, that path (C001-REQ-0523). Add C001-TS-0564 for the alias given in its spellings.
4. Emit the start warning when the Bash tool is available and no Git Bash is found (C001-REQ-0524).

## Verification

- `cargo test -p oxigent-core --test shell_location`
- CI job `test-windows-no-gitbash` runs the tagged cases

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows, tagged ones in the job without Git Bash (C001-DOD-005)
- [ ] Progress reported
