---
id: "C001-T-085"
title: "CLI permission prompts at the terminal"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-045, C001-T-046, C001-T-084]
implements: [C001-REQ-1214, C001-REQ-1215, C001-REQ-1216, C001-REQ-1217, C001-REQ-1233, C001-REQ-1246]
satisfies_ac: []
verified_by: [C001-TS-1234, C001-TS-1235, C001-TS-1236, C001-TS-1237, C001-TS-1238, C001-TS-1239, C001-TS-1240, C001-TS-1276, C001-TS-1277, C001-TS-1278, C001-TS-1279, C001-TS-1296, C001-TS-1316, C001-TS-1317, C001-TS-1318]
components: [C001-COMP-015]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-085 — CLI permission prompts at the terminal

## Intent

Answer permission requests at the terminal on standard error: show the tool, its escaped input and
every update that "allow always" saves (marking a rule that covers a whole directory); offer allow
once, allow always and deny; deny every request when no terminal is attached.

- **Interfaces:** C001-IF-004 "Commands" (permission prompt); C001-IF-001 §8; C001-IF-011 §9.
- **Follow-on:** the end-to-end checks of escaping, typed-ahead discard and the restore sequence at approval prompts are C001-T-106, which depends on this task.
- **DoD:** C001-DOD-012.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/prompts/permission.rs` › `PermissionHandler` implementation | Prompt text, answers, update display |
| add | `crates/oxigent-it/tests/cli_permission.rs` › pty tests | Every scenario |

## Preconditions

- C001-T-045, C001-T-046 and C001-T-084 done.

## Step outline (no production code)

1. Before showing a prompt: restore terminal state and discard pending input (C001-T-083).
2. Show tool, escaped input and the suggested updates (C001-REQ-1214, C001-REQ-1246).
3. Map answers: allow once (C001-REQ-1215), allow always with exactly the shown updates (C001-REQ-1216), deny (C001-REQ-1217).
4. Without a terminal on standard input or standard error, deny with the documented message (C001-REQ-1233).

## Verification

- `cargo test -p oxigent-it --test cli_permission`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)
- [ ] Progress reported
