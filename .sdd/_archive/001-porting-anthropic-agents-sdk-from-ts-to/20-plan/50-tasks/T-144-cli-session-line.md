---
id: "C001-T-144"
title: "CLI session line: the ID of the session a conversation leaves, at every end"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-081, C001-T-083, C001-T-084, C001-T-087, C001-T-088, C001-T-137, C001-T-140, C001-T-142, C001-T-143]
implements: [C001-REQ-1268, C001-REQ-1269]
satisfies_ac: []
verified_by: [C001-TS-1372, C001-TS-1373, C001-TS-1374, C001-TS-1375, C001-TS-1376, C001-TS-1377, C001-TS-1379, C001-TS-1381, C001-TS-1383]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016, C001-RISK-030, C001-RISK-033, C001-RISK-034]
estimate: M
report: { commit: 5918a01, completed_at: 2026-12-07, notes: "commits 10f1c32 893d26c 5918a01; unit red 5/5 then green; done run ci 47934712365 / 1 on 5918a01: every blocking leg green and test-windows-cli green on the same attempt; @unix TS-1374 on Linux and macOS; no done CLI test needed a change on any platform" }
---

# C001-T-144 — CLI session line: the ID of the session a conversation leaves, at every end

## Intent

When a line-based conversation ends, the CLI app writes `session <id>` to standard error as its
last line, after the restore sequence when that is due, so the user can resume the session just
left. The five ends are `exit`, end of input and Ctrl+C at the input prompt (exit 0), a
termination signal at any moment (exit 143), and an SDK error that ends the app after
`Client::connect` has succeeded (exit 3). The line is written only for a session that the resume
flag can open: a continued or resumed session, or a new session for which
`recent_exchanges(&options, &id, 0)` succeeds. Single-turn runs, session listings, failed starts
and new sessions without a transcript write none.

- **Decisions:** Q-cliexitid-01 (10-spec questions-log Round 48, "Conversations only"),
  Q-cliexitid-02 (Round 51, "Leave it out"), Q-cliexitid-03 (Round 52, "Follow exactly").
- **Interfaces:** C001-IF-004 "Session line" (condition, "Read-back check for a new session",
  ends, runs, order at the end), "Terminal state" item 3, "Signals", "Exit codes"; C001-IF-001 §10
  (`recent_exchanges`); architecture sequence `60-architecture/sequences/cli-resume-display-exit.md`.
- **Read-back check (Q-cliexitid-03):** the app keeps one fact about the session: whether the run
  continued or resumed it (`-c`, `-r`). For a new session it calls `oxigent::recent_exchanges` with
  the `Options` the conversation was started with, the ID of `Client::session_id` and the limit 0,
  after step 1 of C001-IF-004 "Order at the end" (close, or cancel on a termination) and before the
  restore sequence. On `Ok` it writes the line; on any error it writes no line and nothing else for
  that error. A continued or resumed session gets no check. The call reads only and takes no lock
  (C001-REQ-0940, C001-REQ-0941, built by C001-T-141), so it cannot make a later resume fail. The
  app no longer tracks whether a `Client::send` returned `Ok`: a new session whose turns all
  failed their setup, or whose first setup was cut short by the end, has no transcript and gets no
  line (C001-TS-1381).
- **Placement:** every part is in the closure: `recent_exchanges` (C001-T-140, listed directly),
  the conversation loop, its ends and its session trait (C001-T-084), the interrupt and termination
  paths and the interrupted and terminated single-turn runs of C001-TS-1377 (C001-T-088), the
  restore sequence and its injection seams (C001-T-083), the `json` and JSON-lines conversation of
  C001-TS-1373 (C001-T-081, C001-T-084), the continue and resume flags, the SDK error report and
  the exit codes (C001-T-087), the session listing of the fifth row of C001-TS-1377 (C001-T-142),
  the `turn_setup_failed` result of C001-TS-1381 (C001-T-067, through C001-T-140), the CAP-12
  harness rules (C001-T-137), the transcript-writing helper (C001-T-140) and the `pty` mixed mode
  and the `mock-api` hold step (C001-T-143).
- **D-055 (Q-d055-01, 20-plan questions-log Round 24, option A):** this task no longer waits for
  C001-T-139. It relies on C001-T-139 step 1 (built in a48f47a; its Linux and macOS evidence
  comes in run R, before this task starts) for the hang reports and `--no-fail-fast` on both
  Windows test steps, and on C001-T-139's Windows CLI job. After this task is reported `done`,
  C001-T-139 makes its restoring commit (the `cli_*` targets back in the blocking Windows leg,
  `test-windows-cli` removed), which moves C001-T-139 to `in-progress` and is the first counted-run
  commit; its 10 counted runs also cover this task's terminal tests (C001-T-139, "Counted runs";
  Q-d052windows-01, 20-plan questions-log Round 27). So this task's own commits are the last of
  the branch before that commit. A hang in a CI run of this task follows `handoff.md`, rule "D-052
  recurrence and the Windows CLI job", point 4. A timeout is this task's own failure, fixed under
  this task's ID and not added to D-052, when it occurs in a test that this task added, or when
  its hang report points to this task's own changes; a timeout in a done CLI test that this task
  brings up to date in its assertions only stays D-052 evidence (Q-t139early-01, Round 25,
  "added"; critic CR-106; same rule, point 4, "Own failure").
- **Windows evidence while D-052 is open (same rule, point 4):** `cli_session_line.rs` and the
  done `cli_*.rs` files this task brings up to date are `cli_*` targets, which the blocking Windows
  leg of `test` skips. Their Windows evidence is a green attempt of `test-windows-cli` on this
  task's commit, by "run ID / attempt". A hung attempt there is recorded as D-052 evidence and
  rerun. The `conversation_end_` tests and the `win_restore_session_line_` tests of the Windows
  check of C001-TS-1374 (C001-DOD-038) are unit tests of `oxigent-cli` and run in the blocking
  Windows leg of `test` (`win-gb`).
- **Test seam of C001-TS-1383 (the scenario lets 20-plan choose it; `60-test-plan.md` C001-TC-122):**
  `oxigent-cli` has no library target (D-050), so the scenario runs as `#[cfg(test)]` unit tests
  beside the conversation code, named with the prefix `conversation_end_`, one per row, on Linux,
  macOS and Windows. The conversation code already takes its session through the session trait of
  `conversation.rs` (send, message stream, interrupt, cancel, close; built by C001-T-084 for its
  unit tests); this task adds the session ID to that trait, and the binary passes the
  `Client`-backed session. Each test passes a double whose send of "Hello" returns `Ok` and streams
  the success result "OK" and whose send of "More" returns `Error::SessionClosed` (ERR-SES-003,
  Display text "the session is closed"), the input lines from a vector, standard error as a byte
  capture, and options with the storage-directory option on a canonical temporary
  `<home>/.oxigent`. The test writes the transcript of the row (S1 or S2; none for S3) into a
  project directory of its own naming with a small helper of the CLI's test code, as the `capture_`
  tests of C001-T-143 do, because the CLI crate cannot use `oxigent-it` (C001-NFR-013,
  C001-DOD-028); `recent_exchanges` finds an ID in any project (C001-IF-010 §4). The test checks the
  returned status 3, the error line and the last line.
- **C001-TS-1381:** the mixed mode of the `pty` fixture (standard input a pseudo-terminal,
  standard error captured to a file). The test writes the project directory of `<home>/repo` and
  its `project.json` with the `session-files` helper and puts a regular file at its `sessions`
  path, so the first turn's setup fails on the three platforms with no file mode (as in
  C001-TS-0947). The test reads the failed-turn report of "Hello" from the terminal before it sends
  the end, then checks the empty `mock-api` request log, the absent transcript and the unchanged
  regular file.
- **Windows check of C001-TS-1374 (C001-DOD-038):** C001-TS-1374 is `@unix`. On Windows the check
  of its note runs as `#[cfg(windows)]` unit tests beside the code that ends a conversation (the
  end routine of the Targets in `conversation.rs`), named
  with the prefix `win_restore_` like the checks of rule D-044 in `handoff.md`, in `win-gb`:
  standard error a writer capture, the terminal check of standard error injected, the console-mode
  query injected as succeeding with `ENABLE_VIRTUAL_TERMINAL_PROCESSING` set, a fresh run per end of
  C001-TS-1372 (five ends) and per result text ("A" U+001B "[8m" "B", and "Plain."). Each run's
  options name a storage directory that holds the transcript of its session, so that the read-back
  check succeeds and the line is due.
- **Size:** M: nine scenarios with 27 example rows (C001-TS-1381 and C001-TS-1383 add 3 each) and
  the Windows check, within the sizing rule of `10-strategy.md` §6. The code is one flag, one
  read-back call, the session ID on the existing session trait, a close on the `End::Failed`
  paths and one end routine that takes over the error line and the restore that `main.rs` ›
  `line_based` writes today and adds the session line (critic CR-91; M kept).
- **DoD:** C001-DOD-012 (C001-TS-1383 drives the conversation code), C001-DOD-038.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-cli/src/conversation.rs` › session trait | The session ID added to the trait (`Client::session_id` in the `Client`-backed session); the existing test doubles return a fixed ID |
| modify | `crates/oxigent-cli/src/conversation.rs` › `converse` | A flag set when the run continued or resumed the session, kept in the conversation state; the `End::Failed` paths (a failed `send` or a failed message stream) close the session before they return, as `exit`, end of input and Ctrl+C at the input prompt already do (step 1 of C001-IF-004 "Order at the end"; critic CR-91) |
| modify | `crates/oxigent-cli/src/conversation.rs` › `terminate` | The termination path (a termination signal at the input prompt or while a turn runs, delivered by the `SignalSource` of `signals.rs`, which is not changed) keeps cancelling the session and draining its stream; it then hands over to the end routine below with the termination end (exit 143) |
| add | `crates/oxigent-cli/src/conversation.rs` › end routine of a line-based conversation | One routine, beside `converse`, takes the `End` of `converse`, the session ID, the continued-or-resumed flag, the conversation's options and the writers, and writes the end in the order of C001-IF-004 "Session line": the `error:` line of an SDK error (`End::Failed`, exit 3) first; then for a new session the read-back check (`oxigent::recent_exchanges` with the conversation's options, the session ID and limit 0); then the restore sequence when due (`terminal::write_restore`); then `session <id>` as the last line, at the five ends that C001-IF-004 names, when the session was continued or resumed or the check returned `Ok`; and returns the exit status (0, 3 or 143; `End::NoResult` keeps its error line and status as built). `#[cfg(test)]` tests `conversation_end_…` of the three rows of C001-TS-1383 drive `converse` and this routine with the session double; `#[cfg(windows)]` tests `win_restore_session_line_…` of the Windows check of C001-TS-1374 sit beside it, as `conversation.rs` › `win_restore_tests` and `main.rs` › `win_restore_tests` do |
| modify | `crates/oxigent-cli/src/main.rs` › `line_based` | Today it writes the error line, the exit status and the restore itself after `converse` returns (the caller of `terminal::write_restore` at the end of a conversation). It now keeps a copy of the options taken before `conversation::ClientSession::connect` and the continued-or-resumed flag, and hands the `End` of `converse` to the end routine above, whose status it returns. A failed start (the error of `with_handlers` or of the connect, before `converse` runs) stays as built: its error line, exit 3 and the restore when due, with no read-back check and no session line (C001-TS-1376) |
| add | `crates/oxigent-it/tests/cli_session_line.rs` › binary scenarios | Tests of C001-TS-1372, C001-TS-1373, C001-TS-1374 (`#[cfg(unix)]`), C001-TS-1375, C001-TS-1376, C001-TS-1377, C001-TS-1379 and C001-TS-1381 through the binary; standard error captured to a file in the first mixed mode of C001-T-143 where the scenario says so; every terminal run that reads standard output (C001-TS-1373 among them) in the `pty` capture mode of C001-T-083 or in the first mixed mode, both of which capture standard output apart (CR-92); `<ID>` of C001-TS-1372 read as the file name of the only transcript under `<home>/.oxigent`. Where `60-test-plan.md` gives a scenario another file, the test plan wins |
| modify | done CLI tests of C001-TC-079 to C001-TC-090 (`crates/oxigent-it/tests/cli_*.rs`) | Test-only updates where a line-based conversation whose session has a transcript now ends with the session line (a check of an empty standard error or of its last line), each named in the task report (`60-test-plan.md` §11 item 83, "Regression of done CLI tests") |

## Preconditions

- C001-T-140, C001-T-142 and C001-T-143 done; C001-T-139 step 1 built (a48f47a), its Windows CLI
  job in place and its steps 2 and 3 ended (`handoff.md`, rule "D-052 recurrence and the Windows
  CLI job", point 2); the earlier-milestone tasks of `depends_on` done.
- The spec revision of 10-spec questions-log Rounds 48 to 52 and this plan revision are approved
  (G2, G3).

## Step outline (no production code)

1. Write the tests of the 9 scenarios, the `conversation_end_` unit tests and the Windows unit
   tests first; record which fail.
2. Add the session ID to the session trait and the "continued or resumed" flag to the
   conversation state.
3. Close the session on the `End::Failed` paths of `converse`, build the end routine (error line,
   read-back check, restore, session line last, exit status) beside `converse`, and make
   `main.rs` › `line_based` and the termination path (`terminate`) hand every end to it instead of
   writing the error line and the restore themselves: the four ends of the conversation code
   (`exit`, end of input, Ctrl+C at the input prompt, SDK error after the start) and the
   termination. Each end of C001-TS-1372 then writes the line exactly once, as the last line, and
   an SDK error writes its error line before it (C001-TS-1383).
4. Check the runs that must stay silent: single-turn runs (text, `json`, interrupted with 130,
   terminated with 143), the listing (C001-TS-1377), a failed start (C001-TS-1376), a new
   conversation that ends before a first message, white-space line included (C001-TS-1379), a new
   conversation whose first turn failed its setup (C001-TS-1381) and a new session without a
   transcript that ends with an SDK error (row 3 of C001-TS-1383).
5. Run the whole CLI suite on Linux, macOS and Windows (on Windows in `test-windows-cli` while
   D-052 is open) and bring the done tests that meet the new line up to date as test-only changes,
   each named in the report.
6. Run the tests on Linux, macOS and Windows, C001-TS-1374 on Linux and macOS, and the
   `win_restore_session_line_` tests in `win-gb`.

## Verification

- `cargo test -p oxigent-cli conversation_end`
- `cargo test -p oxigent-cli win_restore_session_line` (Windows)
- `cargo test -p oxigent-it --test cli_session_line`
- The `test` job runs every `cli_*.rs` file green on Linux and macOS, and `test-windows-cli` on Windows while D-052 is open

## Done when

- [ ] C001-TS-1372, C001-TS-1373, C001-TS-1375, C001-TS-1376, C001-TS-1377, C001-TS-1379 and C001-TS-1381 pass through the binary on Linux, macOS and Windows, and C001-TS-1374 on Linux and macOS (C001-DOD-012)
- [ ] C001-TS-1383 passes as three `conversation_end_` unit tests on the three platforms, with the real `recent_exchanges` deciding the line for the new sessions (C001-DOD-012)
- [ ] No end path writes the session line for a new session whose read-back check fails, and no path writes it before the restore sequence or the error line
- [ ] The Windows check of C001-TS-1374 passes in `win-gb` for the five ends and both result texts (C001-DOD-038)
- [ ] The done CLI tests changed for the session line are named in the report, and every `cli_*.rs` file passes on the three platforms
- [ ] The `done` report names a `ci` run in which every blocking leg is green and, by "run ID / attempt", a green attempt of `test-windows-cli` on the same commit as the Windows evidence of the `cli_*` targets (`handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 4)
- [ ] Progress reported
