---
id: "C001-T-106"
title: "Approval prompts end to end: escaping, typed-ahead discard and restore sequence"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-085]
implements: [C001-REQ-1242, C001-REQ-1244, C001-REQ-1248]
satisfies_ac: []
verified_by: [C001-TS-1301, C001-TS-1302, C001-TS-1304, C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327, C001-TS-1333]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016, C001-RISK-033]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-106 — Approval prompts end to end: escaping, typed-ahead discard and restore sequence

## Intent

Prove at the binary level that the approval prompt of C001-T-085 applies the escaping of C001-T-082
and the input discard and restore sequence of C001-T-083: a hostile tool input or tool name shows
visible escapes, a typed-ahead line or partial line never answers the prompt, and every prompt that
follows terminal-state-setting output starts with the restore sequence. These scenarios need the
prompt and the conversation loop, so they cannot run in C001-T-082 or C001-T-083.

- **Interfaces:** C001-IF-004 "Escaping of untrusted text", "Terminal input", "Terminal state".
- **Test cases:** extends C001-TC-084 (`crates/oxigent-it/tests/cli_escape.rs`: C001-TS-1301, C001-TS-1302, C001-TS-1304) and C001-TC-085 (`crates/oxigent-it/tests/cli_terminal.rs`: C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327, C001-TS-1333; the approval-prompt part of check (5) below).
- **`@unix` scenarios (D-044; Q-restorewindows-01, 10-spec questions-log Round 41):** C001-TS-1326, C001-TS-1327 and C001-TS-1333 assert restore-sequence bytes on a terminal standard error, which ConPTY does not pass through. They run under `#[cfg(unix)]` on Linux and macOS only. On Windows, this task writes the approval-prompt part of check (5) of the note under C001-TS-1332 (C001-DOD-037; `60-test-plan.md`, C001-TC-085). It is a `#[cfg(windows)]` unit test of the permission handler of C001-T-085, beside its code, with a name that starts with `win_restore_`. It uses the setup of check (4): the console-mode query result and the terminal check of standard error injected (seams of C001-T-083), and standard error captured. After a result text holding U+001B and "[8m", the restore sequence comes directly before the ERR-CLI-009 notice when typed-ahead lines were discarded, and directly before the first prompt line otherwise. After "Plain.", no restore sequence is written.
- **ConPTY probe (Q-ctrlwindowsmeasure-01, 10-spec questions-log Round 41; Q-ctrlmeasureprobe-01, 20-plan questions-log Round 12; C001-RISK-033):** the Windows legs of C001-TS-1301 and C001-TS-1302 check for raw control characters on a terminal or captured pseudo-terminal standard error. Before this task starts, C001-T-083 runs a probe (its step 9): the setup of C001-TS-1321 on the binary as built under its Windows `pty` harness, not a scenario as written, with outcomes (a) to (c) recorded in its report. If the probe raised a defect, these Windows legs follow the answer to that defect, not the current wording.
- **Size:** M, unchanged: 8 scenarios, three of them now on two platforms, and one Windows unit check.
- **DoD:** C001-DOD-012, C001-DOD-037 (approval-prompt part of check 5).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-it/tests/cli_escape.rs` › approval-prompt escaping tests | C001-TS-1301, C001-TS-1302, C001-TS-1304 |
| modify | `crates/oxigent-it/tests/cli_terminal.rs` › approval-prompt input and terminal-state tests | C001-TS-1311, C001-TS-1312; C001-TS-1326, C001-TS-1327 and C001-TS-1333 under `#[cfg(unix)]` |
| modify | `crates/oxigent-cli/src/prompts/permission.rs` › Windows unit test (`#[cfg(windows)]`, name starting with `win_restore_`) | Approval-prompt part of check (5) of the note under C001-TS-1332, both forms, with the "Plain." counter-case |
| modify | `crates/oxigent-cli/src/prompts/permission.rs` › prompt preamble | Only if a test shows a missing call to the escape wrapper, the discard or the restore writer |

## Preconditions

- C001-T-085 done (and through it C001-T-082, C001-T-083 and C001-T-084).
- The ConPTY probe of C001-T-083 (step 9; Q-ctrlmeasureprobe-01) is recorded in its report with outcomes (a) to (c). If it failed, its defect was raised before this task starts.

## Step outline (no production code)

1. Write the three escaping scenarios with the pty harness; check the raw bytes of standard error, not only the rendered text.
2. Write the typed-ahead and partial-line scenarios; type with the harness delays while `sleep 2` runs.
3. Write the restore-sequence scenarios under `#[cfg(unix)]`, including two prompts from one response (C001-TS-1333).
4. Write the Windows unit test of the approval-prompt part of check (5), both forms and the "Plain." counter-case.
5. Fix any missing preamble call in the permission prompt; no other production change belongs here.

## Verification

- `cargo test -p oxigent-it --test cli_escape`
- `cargo test -p oxigent-it --test cli_terminal`
- `cargo test -p oxigent-cli win_restore_` (on Windows: the approval-prompt part of check 5)

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows, except C001-TS-1326, C001-TS-1327 and C001-TS-1333 (`@unix`), which pass on Linux and macOS only (C001-DOD-012). C001-TS-1302 drives the permission handler instead of the binary
- [ ] On Windows (`win-gb`), the approval-prompt part of check (5) of the note under C001-TS-1332 passes in both forms, with its "Plain." counter-case (C001-DOD-037)
- [ ] Progress reported
