---
id: "C001-T-084"
title: "CLI line-based conversation and the type-ahead queue"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-028, C001-T-079, C001-T-083]
implements: [C001-REQ-1209, C001-REQ-1210, C001-REQ-1211, C001-REQ-1212, C001-REQ-1213, C001-REQ-1243, C001-REQ-1245]
satisfies_ac: []
verified_by: [C001-TS-1226, C001-TS-1227, C001-TS-1228, C001-TS-1229, C001-TS-1230, C001-TS-1231, C001-TS-1232, C001-TS-1233, C001-TS-1294, C001-TS-1295, C001-TS-1310, C001-TS-1314, C001-TS-1324, C001-TS-1329]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-084 — CLI line-based conversation and the type-ahead queue

## Intent

Start a line-based conversation without a prompt argument (or after one with the interactive
flag), end it on end of input or the exit command, ignore empty lines, stay open after a failed
turn, send lines typed during a turn as later turns through a type-ahead queue that every prompt
discards, and never send a prompt answer as a message.

- **Interfaces:** C001-IF-004 "Commands", "Terminal input".
- **Binding rule (C001-ADR-010; C001-IF-004 "Terminal input", recorded by C001-T-100 under Q-specrev-01):** on Windows the stdin reader keeps no cooked console read pending while a turn runs; typed-ahead input stays in the console buffer until the turn ends and is then read line by line. This task depends on that revision through C001-T-083.
- **Terminal state at the input prompt:** C001-TS-1329 (restore sequence at each return to the input prompt, C001-REQ-1248) is written here, in `crates/oxigent-it/tests/cli_terminal.rs`, because it needs the conversation loop.
- **DoD:** C001-DOD-012.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/conversation.rs` › conversation loop on `Client` | Turn sequencing, queue handling |
| add | `crates/oxigent-cli/src/input.rs` › line reader | Unix: background reader; Windows: reads only between turns |
| add | `crates/oxigent-it/tests/cli_conversation.rs` › pty tests | Every scenario |

## Preconditions

- C001-T-028, C001-T-079 and C001-T-083 done.

## Step outline (no production code)

1. Start the conversation (C001-REQ-1209, C001-REQ-1210); end it per C001-REQ-1211; ignore empty lines (C001-REQ-1212); keep it open after a failed turn (C001-REQ-1213).
2. Queue lines typed during a turn and send them as later turns in order (C001-REQ-1243).
3. On every prompt, discard the queue and pending input through C001-T-083; prompt answers bypass the queue (C001-REQ-1245).
4. Implement the Windows reader rule above and test it with input typed during a turn.
5. Call the restore writer of C001-T-083 at each return to the input prompt and add C001-TS-1329.

## Verification

- `cargo test -p oxigent-it --test cli_conversation`
- `cargo test -p oxigent-it --test cli_terminal`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)
- [ ] Progress reported
