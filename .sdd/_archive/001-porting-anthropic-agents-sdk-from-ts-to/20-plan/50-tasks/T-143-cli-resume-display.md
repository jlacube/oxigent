---
id: "C001-T-143"
title: "CLI resume display: the resumed session's ID and its last three exchanges"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-082, C001-T-083, C001-T-084, C001-T-086, C001-T-087, C001-T-137, C001-T-140, C001-T-141]
implements: [C001-REQ-1242, C001-REQ-1254, C001-REQ-1255, C001-REQ-1256, C001-REQ-1257, C001-REQ-1270]
satisfies_ac: []
verified_by: [C001-TS-1338, C001-TS-1339, C001-TS-1343, C001-TS-1344, C001-TS-1345, C001-TS-1346, C001-TS-1347, C001-TS-1348, C001-TS-1349, C001-TS-1350, C001-TS-1351, C001-TS-1352, C001-TS-1353, C001-TS-1354, C001-TS-1355]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016, C001-RISK-033, C001-RISK-034]
estimate: L
report: { commit: ed8c677, completed_at: 2026-12-07, notes: "commits 874bb46 c7bb8ba 3fd457f 0933350 ed8c677 (D-059 fix); capture tests red 14/14 then green; done run ci 47923459168 / 1 on b5c09d1: every leg green, test-windows-cli included, @unix display tests on Linux and macOS" }
---

# C001-T-143 — CLI resume display: the resumed session's ID and its last three exchanges

## Intent

When the user continues or resumes a session in the `text` format with a terminal attached, the
CLI app writes `resumed session <id>` and the session's last three exchanges to standard error
before the first new turn: each prompt and reply line whole, each tool call on one line cut to 80
characters of its JSON input with sorted keys, every value escaped. JSON formats and runs without
a terminal write nothing extra. When the exchanges cannot be read, the app warns and goes on.

- **Decisions:** Q-clireplay-01 (10-spec questions-log Round 48, "ID + last 3 exchanges"),
  Q-clireplay-02 (Round 50, "Show in full").
- **Interfaces:** C001-IF-004 "Resume display" (when, source, layout, lines, prefixes, escape,
  failure), "Escaping of untrusted text", "Terminal is attached"; C001-IF-001 §10
  (`recent_exchanges`); errors.md ERR-CLI-010; architecture sequence
  `60-architecture/sequences/cli-resume-display-exit.md`.
- **Placement:** every part is in the closure: `recent_exchanges` with its failures (C001-T-140;
  C001-TS-1355 needs its ERR-SES-004) and its reads-only guarantees (C001-T-141), the escape (C001-T-082), the injectable terminal
  check of standard error (C001-T-083), the conversation loop (C001-T-084), the trust question
  that orders the two reads of C001-TS-1355 (C001-T-086), the continue and resume flags, the
  start's warning lines and the exit codes (C001-T-087; C001-TS-1348 needs the
  `session.cwd_restored` line of C001-T-069 through it), the CAP-12 harness rules (C001-T-137)
  and the transcript-writing helper (C001-T-140).
- **D-059 (Q-d059-01, 20-plan questions-log Round 30, "Fix under T-143"):** the
  `session.cwd_restored` text that C001-T-069 built differs from errors.md ERR-DIAG-015, so
  C001-TS-1348 fails on it. This task makes the one-line fix in `start.rs` (Targets) under its own
  ID, naming D-059, and is reported `done` with it.
- **D-055 (Q-d055-01, 20-plan questions-log Round 24, option A):** this task no longer waits for
  C001-T-139. It relies on C001-T-139 step 1 (built in a48f47a; its Linux and macOS evidence
  comes in run R, before this task starts) for the hang reports and `--no-fail-fast` on both
  Windows test steps, and on C001-T-139's Windows CLI job; C001-T-139 step 4 (its restoring commit
  and counted runs) comes after C001-T-144 and also covers this task's terminal tests. A hang in a
  CI run of this task follows `handoff.md`, rule "D-052 recurrence and the Windows CLI job",
  point 4. A timeout is this task's own failure, fixed under this task's ID and not added to
  D-052, when it occurs in a test that this task added (its new tests and the mixed-mode
  preflight), or when its hang report points to this task's own changes (its `pty` mixed modes,
  its `mock-api` hold step). A timeout in a done CLI test that this task brings up to date in its
  assertions only stays D-052 evidence (Q-t139early-01, Round 25, "added"; critic CR-106; same
  rule, point 4, "Own failure").
- **Windows evidence while D-052 is open (Q-d052windows-01, 20-plan questions-log Round 27; same
  rule, point 4):** `cli_resume_display.rs`, `cli_harness.rs` (the mixed-mode preflight) and the
  done `cli_*.rs` files it brings up to date are `cli_*` targets, which the blocking Windows leg
  of `test` skips. Their Windows evidence is a green attempt of `test-windows-cli` on this task's
  commit, by "run ID / attempt". A hung attempt there is recorded as D-052 evidence and rerun. The
  `capture_` tests (C001-TS-1339, C001-TS-1351 to C001-TS-1353) and the display's module tests are
  unit tests of `oxigent-cli` and stay in the blocking leg.
- **Resume-display capture (the CAP-12 setup lets 20-plan choose the seam):** `oxigent-cli` has
  no library target (D-050), so C001-TS-1339, C001-TS-1351, C001-TS-1352 and C001-TS-1353 run as
  `#[cfg(test)]` unit tests of the display module on Linux, macOS and Windows. The display code
  takes the options, the session ID, the answer of the terminal check of standard error and a
  writer for standard error. The test passes options from the app's own builder (`run.rs` ›
  `builder`) for `<home>/repo` with one test-only addition, the SDK's storage-directory option
  naming `<home>/.oxigent`, because a unit test cannot set the process's home directory per test;
  it answers the terminal check "terminal" and captures the bytes. The tests are named with the
  prefix `capture_` (C001-TC-120). The test writes the transcript of S1 with a small helper of the
  test module, because the CLI crate cannot use `oxigent-it` or `oxigent-core` (C001-NFR-013,
  C001-DOD-028) and so cannot compute the project key of `<home>/repo`. It writes the transcript
  into a project directory of that storage directory; `recent_exchanges` searches every project
  for an ID (C001-IF-010 §4), so the result does not depend on the project directory's name (the
  test designer confirmed this reading in C001-TC-120). C001-T-144 reuses the helper for its
  `conversation_end_` tests. The binary scenarios use the real project directory of `<home>/repo`
  through the helper of C001-T-140.
- **C001-TS-1351, nine rows:** each row is its own `capture_` test that compares exact bytes: row 1
  the line-feed split, rows 2 to 7 the sessions of 0 to 5 exchanges of C001-TS-1343 and
  C001-TS-1344, rows 8 and 9 the exchanges of C001-TS-1349 and C001-TS-1350.
- **Sorted keys in a tool line (critic CR-139; C001-IF-004 "Resume display", layout item 2.2):**
  the display serialises a tool input as compact JSON with the keys of every object, at every
  depth, in ascending order of their Unicode scalar values, then cuts it. The display sorts the
  keys itself and does not rely on serde_json's default map, so a dependency that turns serde_json's
  `preserve_order` feature on through feature unification cannot change the line. The two-key row
  of C001-TS-1353 writes the call's input in the transcript line as raw JSON with `"timeout"`
  before `"command"`, not through a serialiser that would reorder it.
- **Pseudo-terminal harness (`60-test-plan.md` §2 `pty` row, §11 item 83):** this task adds the
  `pty` extensions of the session additions to the shared CLI harness: the resume-display
  scenarios open the terminal with 200 columns (`terminal_size`); two mixed modes, standard input a
  pseudo-terminal with standard error captured to a file, and standard input a pipe with standard
  error on the pseudo-terminal (rows 3 and 4 of C001-TS-1354; C001-T-144 uses the first); and a
  preflight self-test in `cli_harness.rs` that reports per platform whether the child sees standard
  input as a terminal and standard error as none, and the reverse. Both mixed modes capture
  standard output apart, and the terminal runs that read standard output (C001-TS-1345, rows 1
  and 2 of C001-TS-1354, C001-TS-1355) use the `pty` capture mode of C001-T-083 (critic CR-92):
  on Windows the terminal transcript holds ConPTY's own sequences and no line ends (D-045), so
  "OK\n" cannot be read from it. If the ConPTY mode cannot give a
  mixed mode on Windows, this task raises a defect on the scenarios concerned before it is reported
  done, as C001-T-083 did with its probe. It also adds a `mock-api` hold step (a response held until
  the test releases it) if the script DSL has none by then; C001-TS-1345 and row 5 of C001-TS-1372
  (C001-T-144) use it.
- **Windows (critic CR-128):** on Windows the text of standard error at a terminal has no line ends
  (ConPTY renders a line feed as a cursor move, D-045), so the scenarios that check exact or
  consecutive lines there are `@unix`: C001-TS-1338 (bytes, D-045), C001-TS-1343, C001-TS-1344,
  C001-TS-1349 and C001-TS-1350. Their Windows checks run through the capture: C001-TS-1339 for
  C001-TS-1338, rows 2 to 7 of C001-TS-1351 for C001-TS-1343 and C001-TS-1344, rows 8 and 9 for
  C001-TS-1349 and C001-TS-1350. C001-TS-1345, C001-TS-1347, C001-TS-1348 and C001-TS-1355 check
  texts by substring and first-occurrence order, and C001-TS-1346 and C001-TS-1354 check the
  absence of lines, so they run through the binary on the three platforms; the text of standard
  error is read with the ConPTY sequences removed.
- **DoD:** C001-DOD-012 (C001-TS-1339, C001-TS-1351, C001-TS-1352 and C001-TS-1353 drive the
  resume-display code).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/resume.rs` › display module | Writes the display when `-c` or `-r` is given, the format is `text` and a terminal is attached: calls `oxigent::recent_exchanges` with limit 3 and the ID of `Client::session_id`; writes `resumed session <id>`, then per exchange the prompt lines (`  user: `), one tool line per call (`  tool: <name> <input>`, compact JSON with the keys of every object sorted at every depth, cut to 80 Unicode scalar values with `...`), the reply lines (`  model: `); splits at line feeds and drops a carriage return right before one; writes an empty line as the prefix alone; escapes after the split and the cut; on an error writes `warning: cannot show the last exchanges: <Display text> (<code>)` (ERR-CLI-010) after the first line and returns without changing the exit status. `#[cfg(test)]` tests of the four capture scenarios (C001-TS-1351 as nine tests) and module tests of the key sort (nested objects with keys out of order), the cut, the split and the escape order; the transcript-writing helper of the test module |
| modify | `crates/oxigent-cli/src/run.rs` › `single_turn` | Single-turn runs: the display runs between `Client::connect` and `client.send` (after the start's warnings and any trust prompt), so before the first turn is sent; `single_turn` keeps the options it needs for `recent_exchanges` (a copy taken before `Client::connect` consumes them) and receives the display inputs (the `-c` or `-r` flag, the format and the terminal check of standard error) from `main.rs` › `single_turn`; a failed connect writes none (critic CR-91) |
| modify | `crates/oxigent-cli/src/main.rs` › `single_turn`, `line_based` | `single_turn` passes the display inputs to `run.rs` › `single_turn`. `line_based` (line-based conversations and `-i PROMPT`) runs the display after `conversation::ClientSession::connect` has succeeded and before `conversation::converse` sends the first turn or reads the first input line, with a copy of the options taken before the connect; a failed start writes none |
| modify | `crates/oxigent-it/src/cli/harness.rs` and `crates/oxigent-it/src/cli/pty.rs` › stream modes | The two mixed modes of the `pty` row; standard error captured to a file in the first, standard input a pipe in the second. Both capture standard output apart, as the `pty` capture mode of C001-T-083 does, so standard output is never the terminal transcript (critic CR-92) |
| modify | `crates/oxigent-it/tests/cli_harness.rs` › preflight of the mixed modes | One self-test per mixed mode that reports what the child sees on standard input and standard error, per platform |
| modify | `crates/oxigent-it/src/mock_api/mod.rs` › hold step | Only if the script DSL has none: a response held until the test releases it, and the request log showing it held |
| add | `crates/oxigent-it/tests/cli_resume_display.rs` › binary scenarios | Tests of C001-TS-1338, C001-TS-1343, C001-TS-1344, C001-TS-1349 and C001-TS-1350 under `#[cfg(unix)]`, and of C001-TS-1345 to C001-TS-1348, C001-TS-1354 and C001-TS-1355 on the three platforms, through the binary, the terminal opened at 200 columns; C001-TS-1345 holds the mock's answer until the display is complete; rows 3 and 4 of C001-TS-1354 in the mixed modes; the terminal runs that read standard output (C001-TS-1345, rows 1 and 2 of C001-TS-1354, C001-TS-1355) in the `pty` capture mode of C001-T-083, standard output captured apart (CR-92). Where `60-test-plan.md` gives a scenario another file, the test plan wins |
| modify | `crates/oxigent-it/tests/cli_resume_display.rs` › the helpers that only the `@unix` tests use (`display_lines`, `pr_lines`, `ts_1349`, `ts_1350`) | Each carries `#[cfg_attr(not(unix), allow(dead_code))]`, so `cargo clippy --workspace --all-targets -- -D warnings` is clean on Windows. Test-only, no API or scenario change; decided by the conductor under P-01's standing approval (mailbox cnd-0027; `handoff.md`, rule "Mailbox and standing approval"). Built in 2871070, after the task was reported done |
| modify | done CLI tests of C001-TC-079 to C001-TC-090 (`crates/oxigent-it/tests/cli_*.rs`) | Test-only updates where a continued or resumed session at a terminal in the `text` format now shows the resume display, each named in the task report (`60-test-plan.md` §11 item 83, "Regression of done CLI tests") |
| modify | `crates/oxigent/src/start.rs` › the `session.cwd_restored` warning text (ERR-DIAG-015; built by C001-T-069) | D-059 (Q-d059-01, 20-plan questions-log Round 30, "Fix under T-143"): the message becomes the exact text of errors.md ERR-DIAG-015, `session <id> continues in its recorded directory <recorded dir>, not <query dir>`; any test that asserts the old text ("runs in its recorded working directory") is brought to the catalogue text in the same commit. The commit names D-059. C001-TS-1348 is the failing test before the fix. The conductor closes D-059 on that commit with a `ci` run whose blocking legs are green (Q-d059-01) |

## Preconditions

- C001-T-140 and C001-T-141 done: each reported `done` on the first all-green `ci` run after
  C001-T-142 lands (`handoff.md`, rule "D-055 order and evidence (20-plan questions-log Round
  24)", point 2). The start-before-`done` rule of point 3 does not apply to this task (critic
  CR-99). No task, this one included, is reported `done` on a run with a red leg.
- C001-T-139 step 1 built (a48f47a), its Windows CLI job in place and its steps 2 and 3 ended
  (`handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 2); the earlier-milestone
  tasks of `depends_on` done.
- The spec revision of 10-spec questions-log Rounds 48 to 52 and this plan revision are approved
  (G2, G3).

## Step outline (no production code)

1. Add the two mixed modes and their preflight to the harness and run the preflight on the three
   platforms; raise a defect at once if a mode is not available on Windows. Add the hold step if
   the DSL has none.
2. Write the tests of the 15 scenarios, the capture tests in the display module (nine for
   C001-TS-1351) and the binary tests in `oxigent-it`; record which fail.
3. Build the display module and its module tests (the key sort at every depth, the 80-character
   cut by Unicode scalar values and before the escape, the CR-before-LF drop, empty lines, the
   failure warning).
4. Wire it into the start of every run kind at the point C001-IF-004 "Resume display" names
   (`run.rs` › `single_turn` between the connect and the send; `main.rs` › `line_based` between
   the connect and `converse`), and
   check that a JSON format, piped standard input or redirected standard error write nothing
   (C001-TS-1354) and that a failed continue writes nothing (C001-TS-1346).
5. Run C001-TS-1355 with the trust question fixing the order of the two reads (no timing), and
   C001-TS-1345 with the held answer.
6. Run the whole CLI suite on Linux, macOS and Windows (on Windows in `test-windows-cli` while
   D-052 is open); bring the done tests that meet the
   resume display up to date as test-only changes, each named in the report; the `@unix`
   scenarios on Linux and macOS.

## Verification

- `cargo test -p oxigent-cli resume`
- `cargo test -p oxigent-it --test cli_harness`
- `cargo test -p oxigent-it --test cli_resume_display`
- The `test` job runs every `cli_*.rs` file green on Linux and macOS, and `test-windows-cli` on Windows while D-052 is open (the Windows leg of `test` after C001-T-139 restores it)

## Done when

- [ ] C001-TS-1339, C001-TS-1351 (nine rows), C001-TS-1352 and C001-TS-1353 (six rows, the two-key row included) pass as unit tests of the display module on Linux, macOS and Windows (C001-DOD-012)
- [ ] C001-TS-1345 to C001-TS-1348, C001-TS-1354 and C001-TS-1355 pass through the binary on the three platforms, and C001-TS-1338, C001-TS-1343, C001-TS-1344, C001-TS-1349 and C001-TS-1350 on Linux and macOS (C001-DOD-012)
- [ ] The preflight of both mixed modes passes on the three platforms, or a defect names the scenarios a missing mode blocks
- [ ] The module tests of the key sort, the cut, the split, the escape order and the failure warning pass
- [ ] The done CLI tests changed for the resume display are named in the report, and every `cli_*.rs` file passes on the three platforms
- [ ] The `done` report names a `ci` run in which every blocking leg is green and, by "run ID / attempt", a green attempt of `test-windows-cli` on the same commit as the Windows evidence of the `cli_*` targets (`handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 4)
- [ ] Progress reported
