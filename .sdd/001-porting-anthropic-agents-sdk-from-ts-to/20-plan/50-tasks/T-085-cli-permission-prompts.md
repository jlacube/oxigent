---
id: "C001-T-085"
title: "CLI permission prompts at the terminal"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-045, C001-T-046, C001-T-084, C001-T-133, C001-T-134, C001-T-135]
implements: [C001-REQ-1214, C001-REQ-1215, C001-REQ-1216, C001-REQ-1217, C001-REQ-1233, C001-REQ-1244, C001-REQ-1246]
satisfies_ac: []
verified_by: [C001-TS-1234, C001-TS-1235, C001-TS-1236, C001-TS-1237, C001-TS-1238, C001-TS-1239, C001-TS-1240, C001-TS-1276, C001-TS-1277, C001-TS-1278, C001-TS-1279, C001-TS-1296, C001-TS-1316, C001-TS-1317, C001-TS-1318, C001-TS-1224, C001-TS-1314]
components: [C001-COMP-015]
risk_refs: [C001-RISK-033]
estimate: L
report: { commit: ea34691, completed_at: 2026-12-06, notes: "17/17 entries pass on Linux, macOS and Windows (CI 47615964107); code 74b6083, test fix 62360c7; C001-TS-1296 order-free per D-049 (Q-d049order-01) in ea34691: files <home>/outside/a.txt and b.txt, first prompt denied, second allowed; prompt line without allow always reads 'Allow? [y] once, [n] deny:'" }
---

# C001-T-085 — CLI permission prompts at the terminal

## Intent

Answer permission requests at the terminal on standard error: show the tool, its escaped input and
every update that "allow always" saves (marking a rule that covers a whole directory); offer allow
once, allow always and deny; deny every request when no terminal is attached.

- **Interfaces:** C001-IF-004 "Commands" (permission prompt); C001-IF-001 §8; C001-IF-011 §9.
- **Follow-on:** the end-to-end checks of escaping, typed-ahead discard and the restore sequence at approval prompts are C001-T-106, which depends on this task.
- **Unattended runs elsewhere:** C001-TS-1253, C001-TS-1257 and C001-TS-1335 (CAP-12 flag scenarios without a terminal) use this task's no-terminal denial but also need the stderr sink and exit codes of C001-T-087, so they run there; C001-T-087 depends on this task.
- **Suggestions shown and saved:** "allow always" saves the suggested updates (C001-REQ-1216). For Bash calls with a redirection or `tee` target or a leading assignment, those updates approve the call only after the fix of defects D-012 and D-013 (C001-T-133, end of C001-M-05; Q-redirfix-01, 20-plan questions-log Round 7). The exact rules of evaluating parts (D-027, C001-T-134) and the suggestions after directory changes (D-026, C001-T-135) change the suggested updates too. Hence the edges C001-T-133, C001-T-134 and C001-T-135 → C001-T-085.
- **Moved from C001-T-081 (D-043; Q-t081placement-01, 20-plan questions-log Round 11):** C001-TS-1224 (the permission prompt goes to standard error in a JSON format) needs this task's terminal permission prompt and the deny answer, together with the `json` renderer of C001-T-081. It runs in `crates/oxigent-it/tests/cli_json.rs` as the C001-T-085 extension of C001-TC-083, and its record is validated against C001-IF-005. It reads standard output while standard input and standard error are a terminal, so it runs in the `pty` capture mode of the harness, which C001-T-083 builds (its step 6) and whose Windows behaviour its probe part (a) records (critic CR-53). Part (a) passed (a2a3d48; D-045 names C001-TS-1224 as not affected), so the standard-output step runs as written. This task's closure reaches the renderer through C001-T-084, which depends on C001-T-081 since D-043, so no direct edge is needed.
- **Restore sequence before the approval prompt (D-044):** step 1 builds this write point. Its checks are written by C001-T-106, which depends on this task: the `@unix` scenarios C001-TS-1326, C001-TS-1327 and C001-TS-1333, and on Windows the approval-prompt part of check (5) of the note under C001-TS-1332 (`60-test-plan.md`, C001-TC-085).
- **Windows escaping check (D-045; Q-ctrlwindows-01, 10-spec questions-log Round 42):** C001-T-106 tests this task's permission handler on Windows with standard error as a writer capture and the terminal check injected (the note under C001-TS-1321), for the C001-TS-1301 and C001-TS-1302 inputs and the update line of C001-TS-1318. So the handler writes through the standard-error writer and takes the terminal check and the input source that the seams of C001-T-083 make injectable, as the approval-prompt part of check (5) already needs. This task writes no Windows check itself. It proceeds while D-045 is revised (Q-continuet084-01, 10-spec questions-log Round 42): it holds none of the four D-045 scenarios, and C001-TS-1318 was `@unix` before D-045.
- **Prompt preamble (critic CR-64; D-046):** step 1 builds the one preamble that every approval and trust prompt calls first, in the order of C001-IF-004 "Terminal state" item 1: discard the queued lines (queue hook of C001-T-084) and the pending input (C001-T-083), write the restore sequence when armed (C001-T-083), then the ERR-CLI-009 notice with the discarded count when at least one queued line was discarded (C001-REQ-1244). C001-T-086 step 1 reuses it before the trust question. C001-T-106 keeps the terminal checks of C001-REQ-1244 at the approval prompt and fixes only a missing call (its step 6).
- **Approval rows of C001-TS-1314 (D-046; critic CR-60):** C001-TS-1314 is listed here for its approval rows `y` and `a` only, as C001-TS-1306 is listed in C001-T-087 for one step: they need this task's approval prompt, the answer bypass of C001-T-084 step 3 and, for `a`, the update save of C001-T-046. Its trust row `n` runs in C001-T-086; the scenario counts once its three rows pass (`60-test-plan.md` §8 rule 4). The rows run in `cli_conversation.rs` as the C001-T-085 extension of C001-TC-086.
- **No connection before the answer (Q-connectorrecords-02, 20-plan questions-log Round 15; critic CR-66):** the binary runs in its own process, so the test cannot read its test-connector records. For the C001-TS-1236 step "records no connection attempt for "example.com" before the user answers", the test-connector table routes "example.com" to a local recording server that counts accepted connections; the count read before the answer is 0. C001-ADR-009 point 6 is unchanged.
- **Size:** L at 17 entries after D-046: 16 whole scenarios (16 after D-043, 15 before) and the approval rows of C001-TS-1314, plus the shared prompt preamble; the estimate is unchanged.
- **DoD:** C001-DOD-012.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/prompts/permission.rs` › `PermissionHandler` implementation | Prompt text, answers, update display; standard-error writer, terminal check and input source taken through the seams of C001-T-083, so C001-T-106 can drive it with a writer capture |
| add | `crates/oxigent-cli/src/prompts/mod.rs` › prompt preamble | Discard of queued lines and pending input, restore sequence when armed, ERR-CLI-009 notice with its count; called by the permission handler and by the trust handler of C001-T-086 |
| add | `crates/oxigent-it/tests/cli_permission.rs` › pty tests | Every scenario except C001-TS-1224 and C001-TS-1314; C001-TS-1318 under `#[cfg(unix)]`; C001-TS-1236 with "example.com" routed to the local recording server (Q-connectorrecords-02) |
| modify | `crates/oxigent-it/tests/cli_conversation.rs` › pty tests (created by C001-T-084) | The approval rows `y` and `a` of C001-TS-1314 (D-046) |
| modify | `crates/oxigent-it/tests/cli_json.rs` › binary tests (created by C001-T-081) | C001-TS-1224 in the `pty` capture mode of C001-T-083 (standard input and standard error on the terminal, standard output captured apart) with the output-format flag `json` and the answer deny: the prompt text on standard error (the terminal), exactly one line on the captured standard output holding the `json` result, validated against C001-IF-005 |

## Preconditions

- C001-T-045, C001-T-046 and C001-T-084 done (and through C001-T-084, C001-T-081 and C001-T-083).
- C001-T-133, C001-T-134 and C001-T-135 done, so D-012, D-013 and D-019 to D-037 are fixed (C001-M-05 exit).

## Step outline (no production code)

1. Build the prompt preamble and call it before showing a prompt: discard the queued lines through the queue hook of C001-T-084 and the pending input through C001-T-083, write the restore sequence when armed, then the ERR-CLI-009 notice with the discarded count when at least one queued line was discarded (C001-REQ-1244; order of C001-IF-004 "Terminal state" item 1). C001-T-086 reuses it.
2. Show tool, escaped input and the suggested updates (C001-REQ-1214, C001-REQ-1246).
3. Map answers: allow once (C001-REQ-1215), allow always with exactly the shown updates (C001-REQ-1216), deny (C001-REQ-1217).
4. Without a terminal on standard input or standard error, deny with the documented message (C001-REQ-1233).
5. Add C001-TS-1224 to `cli_json.rs` (D-043).
6. Add the approval rows `y` and `a` of C001-TS-1314 to `cli_conversation.rs` (D-046).

## Verification

- `cargo test -p oxigent-it --test cli_permission`
- `cargo test -p oxigent-it --test cli_json`
- `cargo test -p oxigent-it --test cli_conversation`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows, except C001-TS-1318 (`@unix`), which passes on Linux and macOS only (C001-DOD-012); for C001-TS-1314 the approval rows `y` and `a`; C001-TS-1236 with a count of 0 accepted connections at the recording server before the answer (Q-connectorrecords-02)
- [ ] Progress reported
