---
id: "C001-T-140"
title: "SDK session reading: list_sessions, recent_exchanges and the exchanges of a transcript"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-007, C001-T-018, C001-T-027, C001-T-067, C001-T-068, C001-T-069, C001-T-070]
implements: [C001-REQ-0931, C001-REQ-0932, C001-REQ-0933, C001-REQ-0934, C001-REQ-0935, C001-REQ-0936, C001-REQ-0937, C001-REQ-0938, C001-REQ-0939]
satisfies_ac: []
verified_by: [C001-TS-0949, C001-TS-0950, C001-TS-0951, C001-TS-0952, C001-TS-0953, C001-TS-0954, C001-TS-0955, C001-TS-0956, C001-TS-0957, C001-TS-0958, C001-TS-0959, C001-TS-0960, C001-TS-0961, C001-TS-0962, C001-TS-0963, C001-TS-0964, C001-TS-0965, C001-TS-0966, C001-TS-0967, C001-TS-0968, C001-TS-0969, C001-TS-0976]
components: [C001-COMP-001, C001-COMP-007, C001-COMP-014]
risk_refs: [C001-RISK-030, C001-RISK-034]
estimate: L
report: { commit: 144506d, completed_at: 2026-12-07, notes: "done run ci 47906816674 / 1 (7c09efd, run R): all legs green; session_list and session_exchanges passed on Linux, macOS and Windows, the @unix blocks on Linux and macOS; doc green" }
---

# C001-T-140 — SDK session reading: list_sessions, recent_exchanges and the exchanges of a transcript

## Intent

Add the two public SDK functions that read session storage without opening a session:
`list_sessions`, the sessions of the primary working directory newest first with their values,
and `recent_exchanges`, the last exchanges of one session's transcript, with its two lookup
failures. Both rest on one reader in the session store that forms exchanges from transcript
records and on the continue and resume lookups that already exist. The CLI app's session listing
and resume display (C001-T-142, C001-T-143) are built on them.

- **Decision:** Q-sessionhelpers-01 (10-spec questions-log Round 50, "Add the two SDK functions"),
  with the content of Q-clilist-01 and Q-clireplay-01 (Round 48); they bring forward part of the
  session helpers that C001-DEC-005 defers.
- **Interfaces:** C001-IF-001 §10 "Reading sessions without opening them" (signatures, result
  types, error table); C001-IF-010 §4 "Listing" and "Exchanges"; C001-IF-009 (reading rules);
  C001-IF-002 (diagnostic code `session.transcript_unreadable`, ERR-DIAG-016); errors.md
  ERR-SES-001, ERR-SES-004.
- **Split (sizing rule, `10-strategy.md` §6):** CAP-09 defines 28 scenarios for the two functions,
  above the split threshold of 24. The split follows the test cases of `60-test-plan.md` §4.8.
  This task holds C001-TC-117 (`list_sessions`) and C001-TC-118 (`recent_exchanges`): content,
  order, the listing's warning and the two lookup failures, 22 scenarios, L. C001-T-141 holds
  C001-TC-119: the reads-only guarantees and the two start checks (no write, no lock, no
  session-start check, no home directory, working directory gone), 6 scenarios, M, 7 since the
  Linux lock watch C001-TS-0977 (critic CR-129, 10-spec questions-log Round 52). Until
  C001-T-141 is done, the storage directory is resolved as at a session start without the no-home
  scenario, and the working-directory check has no scenario of its own.
- **One order, one candidate set:** the listing takes its candidates and their order from the code
  that a continue uses (`store/lookup.rs`), so that "the first entry is the session a continue
  resumes" (C001-TS-0950) holds by construction rather than by two copies of one rule.
- **Test conventions:** the CAP-09 conventions for C001-TS-0949 to C001-TS-0976 (head of
  `CAP-09-sessions/acceptance.md`): directories under the test's temporary directory, canonical
  paths, the storage-directory option set, no change to the test process's environment,
  modification times set to whole seconds with the standard library's `File::set_modified` (no new
  crate), and the `@unix` examples (a symbolic link, mode 0000, the test not run as root) under
  `#[cfg(unix)]`.
- **Evidence under D-055 (Q-d055evidence-01, 20-plan questions-log Round 24, "First all-green
  run"):** since spec G2 9da6ea8 the `doc` job is red until this task's public items land, and the
  `args.rs` help test is red on every test leg until C001-T-142 lands, so on Linux and macOS cargo
  stops before `oxigent-it`. This task is reported `done` in the first `ci` run after C001-T-142
  lands in which every leg is green and its tests passed on Linux, macOS and Windows, recorded by
  run ID; no dedicated run is needed. While D-052 is open, "every leg" means every blocking leg,
  not the job `test-windows-cli`; this task's tests are no `cli_*` targets, so they stay in the
  blocking legs (Q-d052windows-01, 20-plan questions-log Round 27; `handoff.md`, rule "D-052
  recurrence and the Windows CLI job", point 4). Once all its commits are made and its tests pass locally
  and in the Windows legs, C001-T-141 may start, and C001-T-142 once C001-T-141 is at the same
  point; C001-T-143 waits for this task's `done` report (a consequence of Q-d055-01, option A;
  `handoff.md`, rule "D-055 order and evidence (20-plan questions-log Round 24)", point 3). This
  task does not wait for the `done` reports of C001-T-093 and C001-T-094, which come before it in
  the list (same rule, point 2). No run with a red leg counts as its evidence.
- **DoD:** C001-DOD-009 (the scenarios call the public functions of the `oxigent` crate).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-protocol/src/diagnostic.rs` › `DiagnosticCode` | Variant `SessionTranscriptUnreadable`, wire name `session.transcript_unreadable`, catalogue ID ERR-DIAG-016 (C001-IF-002); its round-trip and catalogue rows in the existing tests of the enum |
| add | `crates/oxigent-core/src/store/reading.rs` › exchange forming and listing | Reads a transcript with the C001-IF-009 rules (cut final line and unknown kinds skipped; any other invalid line or a read error makes it unreadable) and forms its exchanges by C001-IF-010 §4 "Exchanges": prompt text blocks joined by a line feed, images left out; tool calls of the response records in order; reply from the last response's text blocks; context, tool-result and interrupted records in no field. Listing: the continue candidates of a project in the continue order, one entry per readable transcript (ID, modification time, exchange count, first prompt), each unreadable one reported to the caller with its path and reason. Files opened for reading only. Blocking code, called from the facade off the async runtime as the other store reads are |
| modify | `crates/oxigent-core/src/store/lookup.rs` › candidate enumeration of `latest_blocking` | The enumeration and ordering of continue candidates exposed once, used by both `latest_blocking` and the listing; `latest_blocking` keeps its behaviour and its tests |
| modify | `crates/oxigent-core/src/store/mod.rs` › modules | `reading` added |
| add | `crates/oxigent/src/sessions.rs` › `list_sessions`, `recent_exchanges`, `SessionSummary`, `Exchange`, `RecordedToolCall` | As C001-IF-001 §10 states them. The listing emits ERR-DIAG-016 through the options' diagnostics sink for each unreadable transcript. `recent_exchanges` finds the transcript with `store/lookup.rs` › `by_id_blocking`, the project of the `cwd` option first; a lookup miss (no file, a file that is no transcript, an I/O failure of the search) is `Error::SessionNotFound` (ERR-SES-001), never a storage error; an unreadable transcript is `Error::TranscriptUnreadable` with its path and reason (ERR-SES-004), never a partial result. The storage directory is resolved as at a session start; the no-home error, its seam and the working-directory check are C001-T-141's |
| modify | `crates/oxigent/src/lib.rs` › public items | Re-exports of the two functions and the three types; crate docs link them (the full docs pass is C001-T-098) |
| add | `crates/oxigent-it/src/session_files.rs` › transcript-writing helper (`session-files` of `60-test-plan.md`) | Writes a C001-IF-009 transcript named by a session ID into the `sessions/` directory of the project directory of a working directory under a given storage directory, with `project.json` and the missing directories, the exchanges P1/R1 to P`<n>`/R`<n>` or given records, an optional cut final line and an optional whole-second modification time. It serves "the test writes the transcript of S1 for `<dir>`" (CAP-09) and "the app's session storage holds session S1 … for `<dir>`" (CAP-12, under `<home>/.oxigent`), so C001-T-141 to C001-T-144 reuse it. Self-tests: a written transcript is found by `store/lookup.rs` and read back with its exchanges |
| modify | `crates/oxigent-it/src/lib.rs` › modules | `session_files` added |
| add | `crates/oxigent-it/tests/session_list.rs` › C001-TC-117 | Tests of C001-TS-0949 to C001-TS-0957 against `oxigent::list_sessions`, with the helper and a recording diagnostics sink; the `@unix` blocks under `#[cfg(unix)]` |
| add | `crates/oxigent-it/tests/session_exchanges.rs` › C001-TC-118 | Tests of C001-TS-0958 to C001-TS-0969 and C001-TS-0976 against `oxigent::recent_exchanges`; the `@unix` blocks under `#[cfg(unix)]` |

## Preconditions

- C001-T-067, C001-T-068, C001-T-069 and C001-T-070 done (transcripts, lookup, resume and fork;
  C001-TS-0950, C001-TS-0952 and C001-TS-0962 run a continue, a resume and a fork).
- The spec revision of 10-spec questions-log Rounds 48 to 51 and this plan revision are approved
  (G2, G3).
- C001-T-139's Windows CLI job in place and its steps 2 and 3 ended: the fix committed, an
  outside-cause defect raised, or its time box used (`handoff.md`, rule "D-052 recurrence and the
  Windows CLI job", point 2). This task does not wait for P-01's decision on a stop or an
  outside-cause defect (Q-d052order-01, 20-plan questions-log Round 28, "Go on with T-140"). This
  is an order rule of the list, not an edge.

## Step outline (no production code)

1. Build the transcript-writing helper with its self-tests, then write the tests of the 22
   scenarios and record which fail to compile or fail.
2. Add the diagnostic code variant and its catalogue row.
3. Build the reader of `store/reading.rs` with module tests for each exchange rule of C001-IF-010
   §4 (records before the first prompt, a prompt with images only, a response without text, an
   interrupted record, a compaction record between exchanges, a fork's copied records) and for each
   unreadable case (a complete invalid line, a prompt record whose content is a number, a read
   error).
4. Expose the continue candidates of `store/lookup.rs` once and build the listing on them, so a
   file that is no transcript by the first-line rule is no entry and gives no diagnostic, and an
   I/O failure of the search is no match (C001-TS-0953, C001-TS-0957).
5. Build the facade functions and the two failures of `recent_exchanges`, so that every row of
   C001-TS-0967, the project directory with mode 0000 included, gives ERR-SES-001 and every row
   of C001-TS-0968 gives ERR-SES-004 with the Display form of errors.md; C001-TS-0976 leaves the
   storage directory absent.
6. Run the tests on Linux, macOS and Windows; the `@unix` blocks on Linux and macOS.

## Verification

- `cargo test -p oxigent-protocol diagnostic`
- `cargo test -p oxigent-core store::reading`
- `cargo test -p oxigent-core --test session_lookup`
- `cargo test -p oxigent-it --lib session_files`
- `cargo test -p oxigent-it --test session_list`
- `cargo test -p oxigent-it --test session_exchanges`

## Done when

- [ ] C001-TS-0949 to C001-TS-0969 and C001-TS-0976 pass against the public functions on Linux, macOS and Windows, their `@unix` blocks on Linux and macOS (C001-TC-117, C001-TC-118; C001-DOD-009)
- [ ] The module tests of `store/reading.rs` cover every exchange rule and unreadable case of step 3, and the continue tests of C001-T-068 still pass with the shared candidate enumeration
- [ ] `DiagnosticCode::SessionTranscriptUnreadable` round-trips as `session.transcript_unreadable` with catalogue ID ERR-DIAG-016
- [ ] The `doc` job passes, and the `done` report names, by run ID, the first `ci` run after C001-T-142 lands in which every leg is green and this task's tests passed on Linux, macOS and Windows (Q-d055evidence-01)
- [ ] Progress reported
