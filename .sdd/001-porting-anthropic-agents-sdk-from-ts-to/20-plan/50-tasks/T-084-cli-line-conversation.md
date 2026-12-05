---
id: "C001-T-084"
title: "CLI line-based conversation and the type-ahead queue"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: blocked
depends_on: [C001-T-028, C001-T-079, C001-T-081, C001-T-083]
implements: [C001-REQ-1209, C001-REQ-1210, C001-REQ-1211, C001-REQ-1212, C001-REQ-1213, C001-REQ-1243, C001-REQ-1245]
satisfies_ac: []
verified_by: [C001-TS-1226, C001-TS-1227, C001-TS-1228, C001-TS-1229, C001-TS-1230, C001-TS-1231, C001-TS-1232, C001-TS-1233, C001-TS-1294, C001-TS-1295, C001-TS-1310, C001-TS-1314, C001-TS-1324, C001-TS-1329, C001-TS-1205, C001-TS-1208, C001-TS-1216]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016, C001-RISK-033]
estimate: L
report: { commit: b87b7a5, completed_at: null, notes: "14 scenarios pass on 3 platforms (TS-1329 unix) and the win_restore_ input-prompt check 5 with Plain. counter-case, CI 47571529091 green; red recorded (12/13 conversation tests, TS-1205/1208/1216 failed; TS-1228 passed as built); ERR-CLI-006 report written for REQ-1213; blocked: D-046: TS-1310, TS-1314 and TS-1324 need the approval prompt (T-085), the discard warning (T-106) and the trust question (T-086), which depend on T-084" }
---

# C001-T-084 — CLI line-based conversation and the type-ahead queue

## Intent

Start a line-based conversation without a prompt argument (or after one with the interactive
flag), end it on end of input or the exit command, ignore empty lines, stay open after a failed
turn, send lines typed during a turn as later turns through a type-ahead queue that every prompt
discards, and never send a prompt answer as a message.

- **Interfaces:** C001-IF-004 "Commands", "Terminal input".
- **Binding rule (C001-ADR-010; C001-IF-004 "Terminal input", recorded by C001-T-100 under Q-specrev-01):** on Windows the stdin reader keeps no cooked console read pending while a turn runs; typed-ahead input stays in the console buffer until the turn ends and is then read line by line. This task depends on that revision through C001-T-083.
- **Terminal state at the input prompt:** C001-TS-1329 (restore sequence at each return to the input prompt, C001-REQ-1248) is written here, in `crates/oxigent-it/tests/cli_terminal.rs`, because it needs the conversation loop. It is `@unix` (D-044; Q-restorewindows-01, 10-spec questions-log Round 41) and runs under `#[cfg(unix)]` on Linux and macOS. On Windows, this task writes the input-prompt part of check (5) of the note under C001-TS-1332 (C001-DOD-037): with the console-mode query result and the terminal check of standard error injected (seams of C001-T-083) and standard error captured, the restore sequence is written once at each return to the input prompt after a result text holding U+001B and "[8m", and not at all after "Plain.". It is a unit-level test of the conversation loop and extends C001-TC-085.
- **Moved from C001-T-081 (D-043; Q-t081placement-01, 20-plan questions-log Round 11):** C001-TS-1216 (each turn of a line-based conversation with a terminal writes one `json` object with the same session ID) needs this task's conversation loop and the `json` renderer of C001-T-081. It runs in `crates/oxigent-it/tests/cli_json.rs` in the `pty` capture mode as the C001-T-084 extension of C001-TC-083, with both records validated against C001-IF-005. It is also the line-based run of the C001-NFR-011 method (C001-DOD-026). The edge C001-T-081 → C001-T-084 adds the renderer to this task's closure. In the dependency view of `40-work-breakdown.md`, C001-T-081 (L, ends on day 29) now precedes this task in place of C001-T-083 (M, ends on day 28), so the critical path grows by 1 day, from 39.5 to 40.5 days. The calendar, which is the sum of the estimates, does not change, and C001-T-081 is already built (e48a65e).
- **Moved from C001-T-079 (D-042; Q-t079placement-01, 20-plan questions-log Round 8):** C001-TS-1205 (each turn of a conversation writes its own line in the text format) and C001-TS-1208 (preset prompt in a line-based conversation) need the line-based conversation with a terminal, which this task builds; the text renderer and the preset prompt come from C001-T-079. They run in `crates/oxigent-it/tests/cli_single_turn.rs` in the `pty` capture mode as the C001-T-084 extension of C001-TC-080.
- **Standard output with a terminal (critic CR-53):** C001-TS-1205, C001-TS-1208 and C001-TS-1216 read standard output while standard input and standard error are a terminal (CAP-12 setup "with a terminal"). They run in the `pty` capture mode of the harness, which C001-T-083 builds (its step 6) and whose Windows behaviour its probe part (a) records. Part (a) passed (a2a3d48; D-045 names these runs as not affected), so these steps run as written. This task proceeds while D-045 is revised (Q-continuet084-01, 10-spec questions-log Round 42): it holds none of the four D-045 scenarios.
- **Size:** L at 17 scenarios after D-043 (16 after D-042, 14 before; sizing rule of `10-strategy.md` §6), plus one Windows unit check; the estimate is unchanged.
- **DoD:** C001-DOD-012, C001-DOD-026 (line-based run), C001-DOD-037 (input-prompt part of check 5).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/conversation.rs` › conversation loop on `Client` | Turn sequencing, queue handling |
| add | `crates/oxigent-cli/src/input.rs` › line reader | Unix: background reader; Windows: reads only between turns |
| add | `crates/oxigent-it/tests/cli_conversation.rs` › pty tests | Every scenario except C001-TS-1329, the D-042 scenarios and C001-TS-1216 |
| modify | `crates/oxigent-it/tests/cli_single_turn.rs` › binary tests (created by C001-T-079) | C001-TS-1205 and C001-TS-1208 in the `pty` capture mode of C001-T-083 (standard input and standard error on the terminal, standard output captured apart): two entered lines and the two answer lines on standard output; the system prompt of the first request read from the mock |
| modify | `crates/oxigent-it/tests/cli_terminal.rs` › pty tests (created by C001-T-083) | C001-TS-1329 under `#[cfg(unix)]` |
| modify | `crates/oxigent-it/tests/cli_json.rs` › binary tests (created by C001-T-081) | C001-TS-1216 in the `pty` capture mode of C001-T-083 with the output-format flag `json`: exactly 2 lines on the captured standard output, the same session ID, the result texts "One" and "Two" in that order, each record validated against C001-IF-005 |
| add | `crates/oxigent-cli/src/conversation.rs` › Windows unit test (`#[cfg(windows)]`, name starting with `win_restore_`) | Input-prompt part of check (5) of the note under C001-TS-1332, with its "Plain." counter-case |

## Preconditions

- C001-T-028, C001-T-079, C001-T-081 and C001-T-083 done.
- The ConPTY probe of C001-T-083 (step 9) is recorded in its report (a2a3d48): part (a) passed.

## Step outline (no production code)

1. Start the conversation (C001-REQ-1209, C001-REQ-1210); end it per C001-REQ-1211; ignore empty lines (C001-REQ-1212); keep it open after a failed turn (C001-REQ-1213).
2. Queue lines typed during a turn and send them as later turns in order (C001-REQ-1243).
3. On every prompt, discard the queue and pending input through C001-T-083; prompt answers bypass the queue (C001-REQ-1245).
4. Implement the Windows reader rule above and test it with input typed during a turn.
5. Call the restore writer of C001-T-083 at each return to the input prompt. Add C001-TS-1329 (`#[cfg(unix)]`) and the Windows unit test of the input-prompt part of check (5).
6. Add C001-TS-1205 and C001-TS-1208 to `cli_single_turn.rs`.
7. Add C001-TS-1216 to `cli_json.rs` and validate its records (D-043).

## Verification

- `cargo test -p oxigent-it --test cli_conversation`
- `cargo test -p oxigent-it --test cli_terminal`
- `cargo test -p oxigent-it --test cli_single_turn`
- `cargo test -p oxigent-it --test cli_json`
- `cargo test -p oxigent-cli win_restore_` (on Windows: the input-prompt part of check 5)

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows, except C001-TS-1329 (`@unix`), which passes on Linux and macOS only (C001-DOD-012)
- [ ] On Windows (`win-gb`), the input-prompt part of check (5) of the note under C001-TS-1332 passes, with its "Plain." counter-case (C001-DOD-037)
- [ ] The records of C001-TS-1216 validate against C001-IF-005 (C001-DOD-026)
- [ ] Progress reported
