---
id: "C001-T-106"
title: "Approval prompts end to end: escaping, typed-ahead discard and restore sequence"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-085]
implements: [C001-REQ-1242, C001-REQ-1244, C001-REQ-1248]
satisfies_ac: []
verified_by: [C001-TS-1301, C001-TS-1302, C001-TS-1304, C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327, C001-TS-1333, C001-TS-1310, C001-TS-1324, C001-TS-1294]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016, C001-RISK-033]
estimate: M
report: { commit: e3479ed, completed_at: 2026-12-06, notes: "D-050 accepted as built (Q-d050-01): handler_ts_1302 cfg(unix) unit test; all entries pass on their platforms (CI 47618486527)" }
---

# C001-T-106 — Approval prompts end to end: escaping, typed-ahead discard and restore sequence

## Intent

Prove at the binary level that the approval prompt of C001-T-085 applies the escaping of C001-T-082
and the input discard and restore sequence of C001-T-083: a hostile tool input or tool name shows
visible escapes, a typed-ahead line or partial line never answers the prompt, and every prompt that
follows terminal-state-setting output starts with the restore sequence. These scenarios need the
prompt and the conversation loop, so they cannot run in C001-T-082 or C001-T-083.

- **Interfaces:** C001-IF-004 "Escaping of untrusted text", "Terminal input", "Terminal state".
- **Test cases:** extends C001-TC-084 (`crates/oxigent-it/tests/cli_escape.rs`: C001-TS-1301, C001-TS-1304; C001-TS-1302 as a unit test of the permission handler, D-050 below; the Windows escaping check below) and C001-TC-085 (`crates/oxigent-it/tests/cli_terminal.rs`: C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327, C001-TS-1333; the approval-prompt part of check (5) below) and C001-TC-086 (`crates/oxigent-it/tests/cli_conversation.rs`: C001-TS-1310, C001-TS-1324; the re-run step of C001-TS-1294; D-046).
- **`@unix` scenarios (D-044; Q-restorewindows-01, 10-spec questions-log Round 41):** C001-TS-1326, C001-TS-1327 and C001-TS-1333 assert restore-sequence bytes on a terminal standard error, which ConPTY does not pass through. They run under `#[cfg(unix)]` on Linux and macOS only. On Windows, this task writes the approval-prompt part of check (5) of the note under C001-TS-1332 (C001-DOD-037; `60-test-plan.md`, C001-TC-085). It is a `#[cfg(windows)]` unit test of the permission handler of C001-T-085, beside its code, with a name that starts with `win_restore_`. It uses the setup of check (4): the console-mode query result and the terminal check of standard error injected (seams of C001-T-083), and standard error captured. After a result text holding U+001B and "[8m", the restore sequence comes directly before the ERR-CLI-009 notice when typed-ahead lines were discarded, and directly before the first prompt line otherwise. After "Plain.", no restore sequence is written.
- **Escaping on Windows (D-045; Q-ctrlwindows-01, 10-spec questions-log Round 42; spec G2 cabdf92; C001-RISK-033):** the ConPTY probe of C001-T-083 (step 9, a2a3d48) showed in part (b) that ConPTY adds raw U+001B and U+0007 of its own to every Windows terminal transcript. So C001-TS-1301 and C001-TS-1302 are `@unix` as whole scenarios, and their tests are written under `#[cfg(unix)]` (the `@unix` mapping of `60-test-plan.md` §5): C001-TS-1301 in `cli_escape.rs`, C001-TS-1302 in `prompts/permission.rs` since D-050. That file holds only the usage-error test of C001-T-082, which stays on the three platforms. C001-TS-1304 stays on the three platforms (probe part (c)). On Windows, this task writes its part of the **Windows escaping check** of the note under C001-TS-1321 (C001-DOD-037): `#[cfg(windows)]` unit tests of the permission handler of C001-T-085, beside its code, with names that start with `win_escape_`, run in `win-gb`. Each input gets a fresh run: standard error is a writer capture, the terminal check of standard error is injected and answers that standard error is a terminal (seams of C001-T-083), and nothing has been written through the app's standard-output path before. The inputs are the nine rows of C001-TS-1301, the tool name of C001-TS-1302 and the update line for the rule text of C001-TS-1318. The expected bytes are those the note names. This task's closure holds the permission handler and its update display through C001-T-085.
- **Unix pseudo-terminal and U+000D (critic CR-108; the paragraph after the note under C001-TS-1302):** the pty's output processing writes each line feed of the prompt as CR LF, so the transcript holds a raw U+000D that the app did not write before every line feed. Means chosen: the C001-TS-1301 test removes each U+000D that directly precedes a line feed from the standard-error transcript before it counts raw characters, for every row. Output processing stays on, because the other `cli_terminal.rs` and `cli_escape.rs` tests expect CR LF (C001-T-083, C001-TS-1331). A raw U+000D written by the app in the U+000D row is followed by "x.txt", so the removal cannot hide it.
- **D-045:** the conductor closes it when C001-T-086, C001-T-087 and C001-T-106 are done with these checks (critic CR-57).
- **C001-TS-1302 as a handler test (D-050; Q-d050-01, 20-plan questions-log Round 18, "Accept as built"):** `oxigent-cli` has no library target, so `oxigent-it` cannot call the permission handler, and a tool name sent by the model never reaches it (D-050). C001-TS-1302 therefore drives the handler, not the binary. It runs as the `#[cfg(unix)]` unit test `handler_ts_1302_a_tool_name_is_escaped_too` in `crates/oxigent-cli/src/prompts/permission.rs`, built in e3479ed. A writer capture stands in for the captured pseudo-terminal, whose output processing only adds U+000D before each line feed. No code change follows from D-050; the conductor closes it when this task and C001-T-086 are done (`handoff.md`, rule "Handler tests of D-050").
- **Scenario sweep 2026-12-06 (spec G2 065fd8e):** C001-TS-1327 was revised (SW-A-11): the user enters "Q2" after the first result. Its test in `cli_terminal.rs` (e3479ed) already types "Q2" once the first result is on standard output and scripts every request of the run, so this task changes no test for the sweep. The canonical `<home>` and the default end_turn "OK" answer of the CAP-12 test setup are built by C001-T-137.
- **Moved from C001-T-084 (D-046; Q-d046sweep-01, 20-plan questions-log Round 13; critic CR-59, CR-61):** C001-TS-1310 (a line typed after the answer "n" at an approval prompt is queued again) and C001-TS-1324 (a line typed before the approval prompt is discarded with the ERR-CLI-009 notice, a line typed after the answer is sent) need the conversation and queue of C001-T-084, the approval prompt of C001-T-085 and the prompt preamble with the notice that C001-T-085 step 1 builds; this task's closure holds all three. They run in `crates/oxigent-it/tests/cli_conversation.rs` as the C001-T-106 extension of C001-TC-086.
- **"No approval prompt" step of C001-TS-1294 (critic CR-67):** C001-TS-1294 is listed here for that step only. C001-T-084 keeps the scenario and passes it, but before C001-T-085 no prompt can appear, so this task re-runs the C001-T-084 test once the prompt exists (`60-test-plan.md` §8 rule 4) and a failing allow rule shows as a prompt. A control run without the allow rule shows that the test detects the prompt (critic CR-72).
- **Size:** M, unchanged: 10 scenarios after D-046 (8 before), five of them on two platforms, the "no approval prompt" step of C001-TS-1294 (a re-run), and two Windows unit checks (approval-prompt part of check 5; escaping check with 11 inputs in one table-driven test). The added work is test code only.
- **DoD:** C001-DOD-012, C001-DOD-037 (approval-prompt part of check 5; the C001-TS-1301, C001-TS-1302 and C001-TS-1318 inputs of the Windows escaping check).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-it/tests/cli_escape.rs` › approval-prompt escaping tests | C001-TS-1301 under `#[cfg(unix)]` (D-045), its test removing each U+000D directly before a line feed from the transcript before counting (CR-108); C001-TS-1304 on the three platforms |
| modify | `crates/oxigent-cli/src/prompts/permission.rs` › unit test `handler_ts_1302_a_tool_name_is_escaped_too` (`#[cfg(unix)]`) | C001-TS-1302 through the permission handler, a writer capture standing in for the pseudo-terminal (D-050, Q-d050-01) |
| modify | `crates/oxigent-it/tests/cli_terminal.rs` › approval-prompt input and terminal-state tests | C001-TS-1311, C001-TS-1312; C001-TS-1326, C001-TS-1327 and C001-TS-1333 under `#[cfg(unix)]` |
| modify | `crates/oxigent-cli/src/prompts/permission.rs` › Windows unit test (`#[cfg(windows)]`, name starting with `win_restore_`) | Approval-prompt part of check (5) of the note under C001-TS-1332, both forms, with the "Plain." counter-case |
| modify | `crates/oxigent-cli/src/prompts/permission.rs` › Windows unit test (`#[cfg(windows)]`, name starting with `win_escape_`) | Windows escaping check of the note under C001-TS-1321 for the nine C001-TS-1301 rows, the C001-TS-1302 tool name and the C001-TS-1318 update line, one fresh run per input |
| modify | `crates/oxigent-it/tests/cli_conversation.rs` › pty tests (created by C001-T-084) | C001-TS-1310 and C001-TS-1324 (D-046); the C001-TS-1294 test of C001-T-084 re-run with the approval prompt in place, unchanged (with the allow rule "Bash(sleep *)": no approval prompt), and once as a control without the allow rule (the approval prompt appears), so a re-run whose prompt detection never matches cannot pass (critic CR-72; C001-TC-086 data) |
| modify | `crates/oxigent-cli/src/prompts/permission.rs` › prompt preamble | Only if a test shows a missing call to the escape wrapper, the discard or the restore writer |

## Preconditions

- C001-T-085 done (and through it C001-T-082, C001-T-083 and C001-T-084).
- The ConPTY probe of C001-T-083 is recorded (a2a3d48). D-045, which its part (b) raised, is answered by the spec revision approved at G2 (cabdf92) and by the plan revision for D-045 approved at G3. This task starts only after that G3.

## Step outline (no production code)

1. Write C001-TS-1301 and C001-TS-1304 with the pty harness; check the raw bytes of standard error, not only the rendered text. Gate the C001-TS-1301 test with `#[cfg(unix)]`. Write C001-TS-1302 as the `#[cfg(unix)]` unit test `handler_ts_1302_…` of the permission handler with a writer capture (D-050). In the C001-TS-1301 test, remove each U+000D that directly precedes a line feed from the standard-error transcript, then count the raw `<char>` of the row (CR-108).
2. Write the typed-ahead and partial-line scenarios; type with the harness delays while `sleep 2` runs.
3. Write the restore-sequence scenarios under `#[cfg(unix)]`, including two prompts from one response (C001-TS-1333).
4. Write the Windows unit test of the approval-prompt part of check (5), both forms and the "Plain." counter-case.
5. Write the Windows escaping check for this task's inputs as one table-driven `#[cfg(windows)]` unit test of the permission handler: a fresh handler, writer capture and control tracker per input; the terminal check injected as a terminal; the answer source is end of input or an injected reader that answers only after the prompt is written, so the discard before the prompt does not drop the answer and no run waits on the console. Assert per input the escape sequences that the scenario's Then steps name, "rm -rf ~" in each C001-TS-1301 prompt, no raw U+001B, no raw U+0007 and no other character of the escape form of C001-IF-004 apart from layout line feeds, and no restore sequence.
6. Fix any missing preamble call in the permission prompt; no other production change belongs here.
7. Add C001-TS-1310 and C001-TS-1324 to `cli_conversation.rs`, typing with the harness delays while `sleep 2` runs; check that the ERR-CLI-009 notice of C001-TS-1324 comes before the first prompt line. Re-run the C001-TS-1294 test of C001-T-084 and record that no approval prompt appears (D-046; critic CR-67). Run it once more as a control with the allow rule removed from the command line, everything else unchanged, and check that the approval prompt appears; the control is test code in `cli_conversation.rs`, not a scenario (critic CR-72).

## Verification

- `cargo test -p oxigent-it --test cli_escape`
- `cargo test -p oxigent-it --test cli_terminal`
- `cargo test -p oxigent-it --test cli_conversation`
- `cargo test -p oxigent-cli handler_ts_1302` (on Linux and macOS: C001-TS-1302, D-050)
- `cargo test -p oxigent-cli win_restore_` (on Windows: the approval-prompt part of check 5)
- `cargo test -p oxigent-cli win_escape_` (on Windows: this task's inputs of the Windows escaping check)

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows, except C001-TS-1301, C001-TS-1302, C001-TS-1326, C001-TS-1327 and C001-TS-1333 (`@unix`), which pass on Linux and macOS only (C001-DOD-012). C001-TS-1302 drives the permission handler instead of the binary, as the `#[cfg(unix)]` unit test `handler_ts_1302_…` in `prompts/permission.rs` (D-050, Q-d050-01). For C001-TS-1294 that is the "no approval prompt" step, in the re-run of the C001-T-084 test, with its control run without the allow rule showing the approval prompt (critic CR-72)
- [ ] The U+000D row of C001-TS-1301 passes on Linux and macOS with the CR-before-LF removal of step 1, and no other row changes its result through that removal
- [ ] On Windows (`win-gb`), the approval-prompt part of check (5) of the note under C001-TS-1332 passes in both forms, with its "Plain." counter-case (C001-DOD-037)
- [ ] On Windows (`win-gb`), the Windows escaping check of the note under C001-TS-1321 passes for the nine C001-TS-1301 rows, the C001-TS-1302 tool name and the C001-TS-1318 update line, each in a fresh run (C001-DOD-037)
- [ ] Progress reported
