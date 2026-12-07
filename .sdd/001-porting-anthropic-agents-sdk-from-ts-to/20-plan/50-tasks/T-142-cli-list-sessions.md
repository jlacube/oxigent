---
id: "C001-T-142"
title: "CLI --list-sessions: the session list of a folder in text and JSON, without side effects"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-078, C001-T-081, C001-T-082, C001-T-084, C001-T-086, C001-T-087, C001-T-137, C001-T-140, C001-T-141]
implements: [C001-REQ-1208, C001-REQ-1209, C001-REQ-1235, C001-REQ-1236, C001-REQ-1258, C001-REQ-1259, C001-REQ-1260, C001-REQ-1261, C001-REQ-1262, C001-REQ-1263, C001-REQ-1264, C001-REQ-1265, C001-REQ-1266, C001-REQ-1267, C001-NFR-011]
satisfies_ac: []
verified_by: [C001-TS-1336, C001-TS-1337, C001-TS-1340, C001-TS-1341, C001-TS-1342, C001-TS-1356, C001-TS-1357, C001-TS-1358, C001-TS-1359, C001-TS-1360, C001-TS-1361, C001-TS-1362, C001-TS-1363, C001-TS-1364, C001-TS-1365, C001-TS-1366, C001-TS-1367, C001-TS-1368, C001-TS-1369, C001-TS-1370, C001-TS-1371, C001-TS-1378, C001-TS-1380, C001-TS-1382]
components: [C001-COMP-015]
risk_refs: [C001-RISK-021, C001-RISK-034]
estimate: L
report: { commit: 6f5a6e7, completed_at: 2026-12-07, notes: "step 1 a85f0ac; code 35859e1 + 6f5a6e7 (D-058 row); done run ci 47906816674 / 1 (run R on 7c09efd): every blocking leg green and test-windows-cli green on the same attempt; args.rs help test green on Linux, macOS, Windows; TS-1382 on Linux" }
---

# C001-T-142 — CLI --list-sessions: the session list of a folder in text and JSON, without side effects

## Intent

Add the `--list-sessions` flag to the `oxigent` binary: it lists the sessions of the working
directory, newest first, one line per session in the `text` format or one C001-IF-016 record per
session in `json` and `jsonl`, and exits. The listing goes through `oxigent::list_sessions`, so it
opens no session, sends no model request, needs no credential, reads no settings file, asks no
trust question, takes no lock, writes no file and never reads standard input.

- **Decision:** Q-clilist-01 (10-spec questions-log Round 48, "--list-sessions flag"),
  Q-clilistjson-01 (Round 51, "Cut, same as text").
- **Interfaces:** C001-IF-004 "Synopsis", "Commands", "Session list" items 1 to 6, "Signals"
  (Ctrl+C and termination during a listing), "Exit codes", "Output"; C001-IF-016
  (`cli-session-list.schema.json`); errors.md §4 (ERR-CLI-001, ERR-CLI-003, ERR-CLI-007).
- **Schema copy (`handoff.md`, rule "Schema copies"):** the revision adds
  `10-spec/50-interfaces/cli-session-list.schema.json`, and the `metadata` job's check
  (`scripts/ci/check_schemas.py`) fails while `schemas/v1/` has no byte-identical copy. The revised
  spec is committed (9da6ea8), so the `metadata` job failed from that commit on. Step 1 of this
  task, the copy, was committed in a85f0ac, after G3 (eb99d12) and before every other task commit
  (C001-T-093's a0fad27 and C001-T-096's 45c76b2 came after it), although C001-T-140 and
  C001-T-141 were not done then. That commit is the one exception to the list rule of `handoff.md`
  (critic CR-90): it carries this task's ID, and the task stays `todo` after it. The task is
  reported `in-progress` only when step 2 starts, in list order, and its `done` report names
  a85f0ac in its note.
- **D-055 (Q-d055-01, 20-plan questions-log Round 24, option A):** since spec G2 9da6ea8 the help
  test `crates/oxigent-cli/tests/args.rs` › `help_text_matches_the_synopsis_of_c001_if_004` is red
  on every test leg, because the IF-004 synopsis gained `--list-sessions`; it turns green with the
  usage text of this task (`help.rs`). Until then cargo stops at `args.rs` on Linux and macOS, so
  `oxigent-it` never runs there. This task therefore no longer waits for C001-T-139: it relies on
  C001-T-139 step 1 (built in a48f47a, green on Windows) for the hang reports and `--no-fail-fast`
  on both Windows test steps, and on C001-T-139's Windows CLI job; C001-T-139 step 4 (its
  restoring commit and counted runs) comes after C001-T-144. The first `ci` run after this task
  lands is run R, the first Linux and macOS run of C001-T-139 step 1; a failure of that step-1
  code there is fixed by C001-T-139 at once, under its own ID. A timeout is this task's own
  failure, fixed under its ID and not added to D-052, when it occurs in a test that this task
  added, or when its hang report points to this task's own changes; a timeout in a test of a done
  task whose change here is an assertion only stays D-052 evidence (Q-t139early-01, Round 25,
  "added"; critic CR-106; `handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 4,
  "Own failure").
- **Windows evidence while D-052 is open (Q-d052windows-01, 20-plan questions-log Round 27;
  `handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 4):**
  `cli_list_sessions.rs` is a `cli_*` target, so the blocking Windows leg of `test` skips it. Its
  Windows evidence is a green attempt of `test-windows-cli` on this task's commit, by "run ID /
  attempt". A hung attempt there is recorded as D-052 evidence and rerun. `listing_ts_1371` and
  the parse-step and listing module tests are unit tests of `oxigent-cli` and stay in the blocking
  leg. Run R and the all-green run mean the blocking legs.
- **Placement:** every part the scenarios need is in the closure: `list_sessions` and its
  reads-only guarantees (C001-T-140, C001-T-141), the flag parser and usage errors (C001-T-078),
  the `json` and JSON-lines renderers (C001-T-081), the escape (C001-T-082), the line-based
  conversation that holds a session open in C001-TS-1367 (C001-T-084), the trust prompt that
  C001-TS-1365 shows absent (C001-T-086), the continue flag of C001-TS-1358, the warning sink and
  the exit codes (C001-T-087), the canonical `<home>` and the default "OK" answer (C001-T-137),
  the transcript-writing helper (C001-T-140), the file-tree snapshot with file modes and the
  inotify lock watch (C001-T-141), and the hang reports and `--no-fail-fast` of C001-T-139 step 1
  with its Windows CLI job (D-055 bullet above).
- **Listing route before standard input is touched (C001-IF-004 "Session list" item 3: standard
  input is never read; spec critic, "Downstream (20-plan)"):** today `main` runs
  `check_environment` right after the parse step, and that function reads a non-terminal standard
  input to its end (`crates/oxigent-cli/src/main.rs:70-83`) before the line-based routing
  (`main.rs:114`). The `--list-sessions` route therefore branches off after the parse step and the
  `-C` directory check (`main.rs:61-69`, the same usage error, exit 2) and before line 70: it never
  calls the standard-input part of `check_environment`, never reaches the line-based or
  single-turn routing, and creates no `Client`. The `-C` check is split out so that both routes
  run it unchanged. C001-TS-1337 and C001-TS-1365 (a terminal, nothing written to it) and
  C001-TS-1342 (an endless pipe, which the app must not read) hold the route in place.
- **Terminal runs that read standard output (critic CR-92):** C001-TS-1337, C001-TS-1363 and
  C001-TS-1365 run with a terminal and read standard output. They use the `pty` capture mode of
  C001-T-083: standard input and standard error on the pseudo-terminal, standard output captured
  apart, on the three platforms. In the plain pseudo-terminal mode standard output is the terminal
  transcript, which on Windows holds ConPTY's own sequences and no line ends (D-045).
- **Signals during a listing (critic CR-91):** `signals.rs` is the signal source only
  (`SignalSource`, built by C001-T-088). The listing's Ctrl+C and termination handling lives in
  `sessions.rs` or in the `main.rs` route of the listing, the task's choice, and takes its signals
  from that `SignalSource`; `signals.rs` is not changed.
- **Lock watch of C001-TS-1382 (`@linux`; critic CR-129):** the test uses the inotify helper that
  C001-T-141 adds to `crates/oxigent-it/tests/support/` (the `inotify` feature of the workspace
  `nix`, a Linux-only dev-dependency of `oxigent-it`; no new crate). `cli_list_sessions.rs`
  declares it itself, as `session_reads.rs` does (Targets; Q-t141deviation-01). The watch with `IN_OPEN` on the
  `sessions` directory of the project directory of `<home>/repo` is added before the binary starts
  and read after it exits; the test fails on any event whose name ends with `.lock`. The test runs
  under `#[cfg(target_os = "linux")]`.
- **File tree of C001-TS-1366 (critic CR-129):** the snapshot is that of C001-T-141, file modes
  included on Linux and macOS. The files that capture the listing's standard output and standard
  error lie outside `<home>` (a sibling directory of the test's temporary root), so the snapshot
  after the run does not see them as new paths.
- **Whole-line check of C001-TS-1380 (critic CR-137):** standard error is compared as one whole
  line and a line feed: `error: cwd: . does not exist or is not a directory (ERR-CFG-004)` on
  Linux; on macOS that line, or the same line with the path the operating system reads in place
  of `.`, which ends with `/gone`. The `.` comes from `build()` (C001-IF-001 §3, ERR-CFG-004 row
  for an unreadable current directory), which already maps a failed `std::env::current_dir` to
  option `cwd` and path `.` (`crates/oxigent/src/options.rs`); this task adds no SDK code for it.
- **Test seam of C001-TS-1371 (the scenario lets 20-plan choose it):** `oxigent-cli` has no
  library target (D-050), so the scenario runs as a unit test of the listing module: the listing
  code receives its call of `oxigent::list_sessions` as an injected function and writes to two
  given writers; the test injects a double that returns `Error::Storage` with path `~/.oxigent`
  and the Display text "cannot use ~/.oxigent: no home directory", and captures both writers.
  The binary passes the real function. The unit test is named `listing_ts_1371` (C001-TC-121).
- **C001-NFR-011 run:** the revised method adds `--list-sessions` runs in `json` and JSON-lines
  to the schema validation test, in a folder without a session and in one that holds the sessions
  of the scripted runs plus a session without an exchange and one whose first prompt holds
  control characters and more than 50 characters. This task adds them in `cli_list_sessions.rs`
  (C001-TC-121), beside the runs of C001-T-081, C001-T-084 and C001-T-088 in C001-TC-083.
- **Size:** L at 24 scenarios (C001-TS-1382 added), the top of the 13-to-24 band, with a small
  implementation (one flag, one module, the wiring) and the schema copy; the inotify helper and the
  snapshot come from C001-T-141.
- **DoD:** C001-DOD-012 (C001-TS-1371 drives the session-listing code), C001-DOD-026 (records of
  C001-TS-1336, C001-TS-1361 and C001-TS-1378 against C001-IF-016).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `schemas/v1/cli-session-list.schema.json` | Byte-identical copy of `10-spec/50-interfaces/cli-session-list.schema.json` (step 1, committed first, before the task is reported `in-progress`) |
| modify | `crates/oxigent-cli/src/args.rs` › flag table and conflict checks | `--list-sessions`; usage error ERR-CLI-001, exit 2, naming `--list-sessions` and the other argument, for a `PROMPT` (an empty one included), `-c`, `-r` or `-i`; every other flag value checked as on a run; the `-C` directory check as on a run; the empty-standard-input usage error does not apply to a listing |
| modify | `crates/oxigent-cli/src/help.rs` › usage text | The flag line of the C001-IF-004 Synopsis |
| modify | `crates/oxigent-cli/src/main.rs` › `main`, `check_environment` | The `-C` directory check (lines 61-69) split out of `check_environment` and run by both routes; with `--list-sessions`, after the parse step and that check and before the standard-input read of lines 70-83 and the line-based routing of line 114: the listing module runs and the app exits with its status; standard input is never read, no `Client` is created, and no settings, trust, credential, base-URL, proxy, shell or `OXIGENT_*` variable is read |
| add | `crates/oxigent-cli/src/sessions.rs` › listing module | Builds `Options` with the `cwd` option (the `-C` value when given) and the CLI diagnostics sink (`warning: <message>`, escaped); calls the injected list function; writes one line per entry with a flush after each: `text` per "Session list" item 5 (UTC time cut to whole seconds in `YYYY-MM-DDTHH:MM:SSZ`, `1 turn` or `<n> turns`, prompt start by the white-space step, the 50-character cut with `...` and the escape, no trailing spaces when empty), `json` and `jsonl` as one C001-IF-016 object per line with `first_prompt` after the white-space step and the cut only; an SDK error as `error: <Display text> (<code>)` with exit 3 and nothing on standard output; `#[cfg(test)]` test `listing_ts_1371` of C001-TS-1371 and module tests of the prompt start (white-space step, cut by Unicode scalar values, cut before escape) and of the time format |
| modify | `crates/oxigent-cli/src/sessions.rs` or `crates/oxigent-cli/src/main.rs` › signal handling of a listing | Through the `SignalSource` of `crates/oxigent-cli/src/signals.rs` (unchanged): Ctrl+C ends a listing with `error: interrupted` (ERR-CLI-007) and exit 130, a termination with 143, no session line (C001-IF-004 "Signals"); module tests with a `SignalSource` double, as no scenario covers it |
| add | `crates/oxigent-it/tests/cli_list_sessions.rs` › CAP-12 listing scenarios | Tests of the scenarios of `verified_by` except C001-TS-1371, through the binary; records validated against `schemas/v1/cli-session-list.schema.json` with the schema harness of C001-T-008; C001-TS-1380 (whole-line check) and the mode-0000 row of C001-TS-1368 under `#[cfg(unix)]`; C001-TS-1382 under `#[cfg(target_os = "linux")]` with the inotify helper of C001-T-141, which this file declares as a module under `#[cfg(target_os = "linux")]` with `#[path = "support/lock_watch.rs"]`, not through `tests/support/mod.rs`, whose module the `oxigent` crate's tests include without a `nix` dev-dependency (Q-t141deviation-01, 20-plan questions-log Round 30; 442d0b9); C001-TS-1366 with the snapshot of C001-T-141 (file modes on Linux and macOS) and its capture files outside `<home>`; C001-TS-1337, C001-TS-1363 and C001-TS-1365 in the `pty` capture mode of C001-T-083, standard output captured apart (CR-92). Where `60-test-plan.md` gives a scenario another file, the test plan wins |
| add | `crates/oxigent-it/tests/cli_list_sessions.rs` › C001-NFR-011 listing run | The two `--list-sessions` runs of the revised method (C001-TC-121), in one `<home>` after the scripted runs of the method, each record validated against C001-IF-016 and counted in the schema report |

## Preconditions

- For step 1 only: the spec revision of 10-spec questions-log Rounds 48 to 52 and this plan
  revision are approved (G2, G3). Step 1 is done (a85f0ac; rule "Schema copies").
- For steps 2 to 6 (a consequence of Q-d055-01, option A, 20-plan questions-log Round 24; critic
  CR-99): C001-T-140 and C001-T-141 have all their commits on the branch, and their tests pass
  locally on the implementer's platform and in every CI leg that reaches them (the Windows legs
  while `args.rs` is red). Their `done` reports wait for the first all-green `ci` run after this
  task lands (`handoff.md`, rule "D-055 order and evidence (20-plan questions-log Round 24)",
  points 2 and 3), so this task cannot wait for them. This start rule waives no red leg: no task,
  this one included, is reported `done` on a run with a red leg.
- C001-T-139 step 1 built (a48f47a), its Windows CLI job in place and its steps 2 and 3 ended
  (`handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 2); the earlier-milestone
  tasks of `depends_on` done.

## Step outline (no production code)

1. **Schema copy (done, a85f0ac).** Copy `cli-session-list.schema.json` into `schemas/v1/` byte
   for byte and run `python3 scripts/ci/check_schemas.py`; commit it alone, with this task's ID, as
   the first task commit after G3. Leave the task `todo`: it is reported `in-progress` when step 2
   starts, in list order (Intent, "Schema copy").
2. Write the tests of the 24 scenarios and of the NFR-011 runs first, with the CAP-12 setup
   (canonical `<home>`, the mock with the default "OK" answer, the transcript-writing helper of
   C001-T-140 under `<home>/.oxigent`, the snapshot and the inotify helper of C001-T-141); record
   which fail.
3. Add the flag and its conflicts to the parser, with parse-step unit tests of each conflict and
   of the flags that keep their value checks (C001-TS-1340).
4. Split the `-C` check out of `check_environment` and branch the listing route off before the
   standard-input read and the line-based routing (`main.rs:70-83`, `main.rs:114`), so that
   nothing of a run's start happens before or after the listing; build the listing module and its
   unit tests.
5. Add the signal handling of a listing in `sessions.rs` or the listing route of `main.rs`, through
   the existing `SignalSource`, with its module tests.
6. Run every CLI test file on Linux, macOS and Windows (on Windows in `test-windows-cli` while
   D-052 is open) and the `nogitbash_` CLI tests in `test-windows-no-gitbash`; C001-TS-1380 and the
   mode-0000 row on Linux and macOS; C001-TS-1382 on Linux.

## Verification

- `python3 scripts/ci/check_schemas.py`
- `cargo test -p oxigent-cli sessions`
- `cargo test -p oxigent-cli args`
- `cargo test -p oxigent-it --test cli_list_sessions`
- The `test` job runs every `cli_*.rs` file green on Linux and macOS, and `test-windows-cli` on Windows while D-052 is open (the Windows leg of `test` after C001-T-139 restores it)

## Done when

- [ ] `schemas/v1/cli-session-list.schema.json` is byte-identical to the spec file and the `metadata` job passes, from a85f0ac on; the `done` report names a85f0ac
- [ ] `args.rs` › `help_text_matches_the_synopsis_of_c001_if_004` passes on Linux, macOS and Windows, and the `done` report names a `ci` run, by run ID, in which every blocking leg is green (`handoff.md`, rules "D-055 order and evidence", point 4, and "D-052 recurrence and the Windows CLI job", point 4)
- [ ] The `done` report names, by "run ID / attempt", a green attempt of `test-windows-cli` on the same commit as the Windows evidence of `cli_list_sessions.rs` (Q-d052windows-01)
- [ ] The scenarios of `verified_by` pass on Linux, macOS and Windows through the binary, C001-TS-1380 (standard error compared as a whole line) and the `@unix` row of C001-TS-1368 on Linux and macOS, C001-TS-1382 on Linux with no `IN_OPEN` of a `.lock` file recorded, and C001-TS-1371 as a unit test of the listing module (C001-DOD-012)
- [ ] The listing route branches off before standard input is read: C001-TS-1342 ends without reading the endless pipe, and C001-TS-1337 and C001-TS-1365 exit without input
- [ ] Every session-list record of C001-TS-1336, C001-TS-1361 and C001-TS-1378 and of the two NFR-011 listing runs validates against C001-IF-016, and the schema report counts them (C001-DOD-026)
- [ ] The parse-step, listing and signal module tests pass on the three platforms
- [ ] Progress reported
