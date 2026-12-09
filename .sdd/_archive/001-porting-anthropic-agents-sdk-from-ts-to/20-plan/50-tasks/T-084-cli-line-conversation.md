---
id: "C001-T-084"
title: "CLI line-based conversation and the type-ahead queue"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-028, C001-T-079, C001-T-081, C001-T-083]
implements: [C001-REQ-1209, C001-REQ-1210, C001-REQ-1211, C001-REQ-1212, C001-REQ-1213, C001-REQ-1243, C001-REQ-1245, C001-REQ-1232]
satisfies_ac: []
verified_by: [C001-TS-1226, C001-TS-1227, C001-TS-1228, C001-TS-1229, C001-TS-1230, C001-TS-1231, C001-TS-1232, C001-TS-1233, C001-TS-1294, C001-TS-1295, C001-TS-1329, C001-TS-1205, C001-TS-1208, C001-TS-1216]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016, C001-RISK-033]
estimate: L
report: { commit: 1b67027, completed_at: 2026-12-06, notes: "Step 3 built (0b6b95e, clippy fix 1b67027): Prompts::discard queue hook into the C001-T-083 discard with its count, Prompts::answer read outside the type-ahead queue (Windows one read on request), SharedLines handle for the prompt handlers; queue_hook_/answer_bypass_ tests in input.rs and conversation.rs pass on 3 platforms (CI 47587683840); red: compile errors (no Prompts/SharedLines); steps 1,2,4-7 as b87b7a5 with 14 scenarios passing" }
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
- **Moved out (D-046; Q-d046sweep-01, 20-plan questions-log Round 13; critic CR-59 to CR-61):** C001-TS-1310 and C001-TS-1324 run in C001-T-106, the approval rows of C001-TS-1314 in C001-T-085 and its trust row in C001-T-086, all three in `cli_conversation.rs` as extensions of C001-TC-086. Their steps need the approval prompt, the ERR-CLI-009 notice or the trust question, which tasks that depend on this one build. This task provides the parts they exercise: the queue and re-queue (step 2), the prompt-answer bypass and the queue hook of the prompt preamble (step 3). C001-TS-1294 stays here; C001-T-106 re-runs its "no approval prompt" step once the prompt exists (critic CR-67).
- **Error report of a failed turn (Q-errreport084-01, 20-plan questions-log Round 13):** this task builds the ERR-CLI-006 report for C001-REQ-1213 (C001-TS-1233); C001-T-087 reuses it for single-turn runs. Hence `implements` lists C001-REQ-1232 for the ERR-CLI-006 report part only (Needs check (a) of `60-test-plan.md` §8, §11 item 78; D-046 revision, 2026-12-06); C001-T-087 keeps C001-REQ-1232 and builds the rest of it (the warning sink, steps 2 and 3).
- **Step 3 remains (Q-t084step3-01, 20-plan questions-log Round 16; critic CR-68):** b87b7a5 (report fcefbc1) built steps 1, 2 and 4 to 7 with the 14 entries of `verified_by` passing. It did not build step 3: the reader hands over lines only through its `next` call, the type-ahead lines stay in its channel, and the discard of C001-T-083 has no caller outside tests. Without step 3, a prompt answer on Linux and macOS would enter the type-ahead queue and be sent as a message (C001-REQ-1245). This task stays open until step 3 is built in `input.rs` and `conversation.rs` with the module-level tests of the Targets on Linux, macOS and Windows; the 14 entries do not exercise it. C001-T-085, C001-T-086, C001-T-088 and C001-T-106 wait for it through `depends_on`.
- **Size:** L at 14 scenarios after D-046 (17 after D-043, 16 after D-042, 14 before; sizing rule of `10-strategy.md` §6), plus one Windows unit check and the step 3 module tests; the estimate is unchanged, because L always included step 3. The conductor closes D-046 when this task is done (`handoff.md`, rule "Placement sweep").
- **DoD:** C001-DOD-012, C001-DOD-026 (line-based run), C001-DOD-037 (input-prompt part of check 5).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/conversation.rs` › conversation loop on `Client` | Turn sequencing, queue handling |
| add | `crates/oxigent-cli/src/input.rs` › line reader | Unix: background reader; Windows: reads only between turns |
| add | `crates/oxigent-it/tests/cli_conversation.rs` › pty tests | Every scenario in `verified_by` except C001-TS-1329, the D-042 scenarios and C001-TS-1216 (C001-TS-1310, C001-TS-1314 and C001-TS-1324 are added by their home tasks, D-046) |
| modify | `crates/oxigent-it/tests/cli_single_turn.rs` › binary tests (created by C001-T-079) | C001-TS-1205 and C001-TS-1208 in the `pty` capture mode of C001-T-083 (standard input and standard error on the terminal, standard output captured apart): two entered lines and the two answer lines on standard output; the system prompt of the first request read from the mock |
| modify | `crates/oxigent-it/tests/cli_terminal.rs` › pty tests (created by C001-T-083) | C001-TS-1329 under `#[cfg(unix)]` |
| modify | `crates/oxigent-it/tests/cli_json.rs` › binary tests (created by C001-T-081) | C001-TS-1216 in the `pty` capture mode of C001-T-083 with the output-format flag `json`: exactly 2 lines on the captured standard output, the same session ID, the result texts "One" and "Two" in that order, each record validated against C001-IF-005 |
| add | `crates/oxigent-cli/src/conversation.rs` › Windows unit test (`#[cfg(windows)]`, name starting with `win_restore_`) | Input-prompt part of check (5) of the note under C001-TS-1332, with its "Plain." counter-case |
| modify | `crates/oxigent-cli/src/input.rs` › line reader (built in b87b7a5) | Step 3: the queue hook (queued lines moved from the reader's channel into the discard of C001-T-083, which returns their count) and the prompt-answer read that bypasses the type-ahead queue, on Linux and macOS (background reader) and on Windows (one read on request); the reader can be built on an injected line source for tests |
| modify | `crates/oxigent-cli/src/conversation.rs` › conversation loop (built in b87b7a5) | Step 3: a handle on the reader's queue hook and answer read that the prompt preamble of C001-T-085 and the trust prompt of C001-T-086 can call while a turn runs |
| add | `crates/oxigent-cli/src/input.rs` › module tests (names starting with `queue_hook_` and `answer_bypass_`) | Step 3 on the reader, with an injected line source and an injected drain: `queue_hook_` lines entered during a turn are discarded with their count and never handed to the conversation; `answer_bypass_` the answer read returns the next entered line, which the following `next` call does not return; Windows-only and Unix-only expectations under `#[cfg(windows)]` and `#[cfg(unix)]` |
| add | `crates/oxigent-cli/src/conversation.rs` › module tests (names starting with `queue_hook_` and `answer_bypass_`) | Step 3 in the loop, with the existing session and line fakes and a prompt stand-in called during a turn: the stand-in gets the count of the discarded lines, and the session receives neither the discarded lines nor the answer (C001-REQ-1245) |

## Preconditions

- C001-T-028, C001-T-079, C001-T-081 and C001-T-083 done.
- The ConPTY probe of C001-T-083 (step 9) is recorded in its report (a2a3d48): part (a) passed.

## Step outline (no production code)

1. Start the conversation (C001-REQ-1209, C001-REQ-1210); end it per C001-REQ-1211; ignore empty lines (C001-REQ-1212); keep it open after a failed turn with the ERR-CLI-006 report (C001-REQ-1213; Q-errreport084-01).
2. Queue lines typed during a turn and send them as later turns in order (C001-REQ-1243).
3. Remaining work (Q-t084step3-01). Provide the queue hook through which the prompt preamble of C001-T-085 discards the queued lines and the pending input before every prompt: it moves every line waiting in the reader's channel into the discard of C001-T-083 and returns the count that discard returns, for the ERR-CLI-009 notice of C001-T-085. Provide the answer read: after the hook, a prompt takes the next entered line directly as its answer, so the answer never enters the type-ahead queue and is never sent as a message (C001-REQ-1245). On Linux and macOS the background reader keeps running and the answer read takes its next line; on Windows the answer read asks the reader thread for exactly one line, so no cooked read stays pending after the prompt. Give the conversation loop a handle on both that the prompt handlers can call while a turn runs. Write the `queue_hook_` and `answer_bypass_` module tests of the Targets in `input.rs` and `conversation.rs`; they run on Linux, macOS and Windows.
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
- `cargo test -p oxigent-cli queue_hook_` (on Linux, macOS and Windows: step 3)
- `cargo test -p oxigent-cli answer_bypass_` (on Linux, macOS and Windows: step 3)

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows, except C001-TS-1329 (`@unix`), which passes on Linux and macOS only (C001-DOD-012)
- [ ] On Windows (`win-gb`), the input-prompt part of check (5) of the note under C001-TS-1332 passes, with its "Plain." counter-case (C001-DOD-037)
- [ ] The records of C001-TS-1216 validate against C001-IF-005 (C001-DOD-026)
- [ ] Step 3 is built: the `queue_hook_` and `answer_bypass_` module tests in `input.rs` and `conversation.rs` pass on Linux, macOS and Windows (C001-REQ-1245; Q-t084step3-01)
- [ ] Progress reported
