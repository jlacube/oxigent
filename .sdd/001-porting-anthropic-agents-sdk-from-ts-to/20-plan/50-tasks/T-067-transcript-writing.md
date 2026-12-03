---
id: "C001-T-067"
title: "Session transcripts: creation, append and session metadata"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: blocked
depends_on: [C001-T-008, C001-T-019, C001-T-031]
implements: [C001-REQ-0901, C001-REQ-0902, C001-REQ-0903, C001-REQ-0904, C001-REQ-0905, C001-REQ-0906, C001-REQ-0907, C001-NFR-008]
satisfies_ac: []
verified_by: [C001-TS-0901, C001-TS-0902, C001-TS-0903, C001-TS-0904, C001-TS-0905, C001-TS-0907, C001-TS-0908, C001-TS-0910, C001-TS-0911, C001-TS-01088, C001-TS-01089, C001-TS-0530, C001-TS-0947, C001-TS-0948]
components: [C001-COMP-007]
risk_refs: [C001-RISK-030]
estimate: L
report: { commit: 6b9b7b8, completed_at: null, notes: "blocked: built and passing except C001-TS-0906/0909 (resume) and the compaction row of C001-TS-0908; waiting for the spec revision of D-016, D-017 and D-018 (answered by P-01 2026-12-02)" }
---

# C001-T-067 — Session transcripts: creation, append and session metadata

## Intent

Create one JSON-lines transcript per new persisted session under
`projects/<key>/sessions/<id>.jsonl` (owner-only) during the first turn's setup, report the session
ID at start, append each completed message as one record written whole, record the metadata resume
needs (working directory, model, mode, system prompt, totals), and keep the own record format of
C001-IF-009. A record is complete or absent after a kill (C001-NFR-008).

- **Interfaces:** C001-IF-009 (`transcript-record.schema.json`); C001-IF-010 §1 to §5;
  `errors.md` ERR-STO-001; architecture §6.2 (the decisions of the D-016 to D-018 revision).
- **Scenarios moved here (`60-test-plan.md` §8, critic CR-12):** C001-TS-01088 and C001-TS-01089 (from C001-T-018) need session persistence, and C001-TS-0530 (from C001-T-053) searches the session transcript for a Bash `env` value; all three run in C001-TC-068.
- **Scenarios after the D-016 to D-018 revision (`60-test-plan.md` §12; Q-sessionscenarios-01):**
  - C001-TS-0906 and C001-TS-0909 need a resume and run in C001-T-069; they left this task (D-016).
  - C001-TS-0908 stays here without its compaction summary: a 3-turn session with tool calls and a denied call, every line validated. Its compaction-summary part runs in C001-T-074 (D-016).
  - C001-TS-0947 (a transcript created at turn 2 after turn 1 could not create it) and C001-TS-0948 (`@unit`: no home directory) are new, both in C001-TC-068.
  - C001-TS-0948 keeps its resume variant here. Step 2 resolves the storage directory as the first storage step of every persisted start, new, resumed, continued or forked, before the settings load and before any resume step. A resume of a valid UUID without a home directory therefore fails with `Error::Storage` before any lookup exists. C001-T-068 adds the lookup after that step and keeps the scenario passing.
  - The count stays at 14 scenarios, so the estimate stays L (critic CR-14). The code changes of steps 1 to 6 are small changes to code built at `6b9b7b8`.
- **Session lock of a new session (C001-IF-010 §5):** this task takes it, because the setup that creates `sessions/` and the transcript is built here. It uses the session lock of C001-T-031 (`store/lock.rs`, done), so no new edge is needed. C001-T-068 keeps the lookup and the start lock of a resumed or continued session.
- **DoD:** C001-DOD-001, C001-DOD-005, C001-DOD-009, C001-DOD-023 (feeds), C001-DOD-034 (format doc feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `schemas/v1/transcript-record.schema.json` › whole file | Byte-identical copy of the revised `10-spec/50-interfaces/transcript-record.schema.json`. Its description changed in the revision (cut line, no-transcript rule). This is the first commit of the resumed task (`handoff.md` rule "Schema copies") |
| add | `crates/oxigent-core/src/store/transcript.rs` › transcript writer | Append with one `write_all` per record plus newline, flush per record (built) |
| add | `crates/oxigent-core/src/store/record.rs` › record types | C001-IF-009 shapes (built) |
| modify | `crates/oxigent-core/src/session/mod.rs` › turn setup, around `:507-517` | The prompt record is appended before the prompt joins the history. A failed append is `turn_setup_failed`, and the prompt is then in neither the history nor the transcript (C001-IF-010 §1 "Transcript created at a later turn"; architecture §6.2 "Prompt record before the history") |
| modify | `crates/oxigent/src/start.rs` › storage-directory resolution, around `:673` | Resolved for every persisted start (new, resume, continue, fork) before the settings load and the session lookup. With no `storage_dir` option and no home directory: `Error::Storage` with `path` `~/.oxigent` and an `io::Error` of kind `NotFound`. No error with persistence off (C001-IF-010 §1; `errors.md` ERR-STO-001) |
| modify | `crates/oxigent-core/src/store/dir.rs` › storage-directory resolution | The home directory comes from a resolver that tests can replace (seam for C001-TS-0948); production uses `std::env::home_dir` |
| modify | `crates/oxigent-core/src/store/transcript.rs` › `create_blocking`, around `:157-161` | A file at the transcript's path that is no transcript (its first line is not a complete `session_start` record, an empty file included) is removed and the transcript is created. A file that is a transcript is kept (C001-IF-010 §1, §4) |
| modify | `crates/oxigent-core/src/store/transcript.rs` › `append_blocking`, around `:197-204` | Before each append, a final line without `\n` is cut (C001-IF-009 description; architecture §6.2 "Cut line before an append") |
| modify | `crates/oxigent-core/src/session/mod.rs` › setup of a new session's files | Order `projects/<key>/` with `project.json`, `sessions/`, session lock, transcript. A later setup takes only the steps that have not succeeded. A lock taken before a failed setup stays held until the session ends and is not opened again (C001-IF-010 §1, §5 "When", "After a failed setup") |
| modify | `crates/oxigent-it/tests/support/mod.rs` and the option builders of `crates/oxigent/tests/*.rs` › test options | CAP-01 test harness: persistence off by default, as the CAP-01 test conventions say (critic CR-68). Tests of sessions set it on explicitly |
| add | `crates/oxigent-core/tests/transcript.rs` › tests and schema validation | Every scenario except C001-TS-0530 and C001-TS-0948. C001-TS-01088 and C001-TS-01089 use the recording diagnostics sink. Module-level checks of the replaced file, the kept lock, the cut line and the prompt record before the history |
| modify | `crates/oxigent/tests/bash_env.rs` › C001-TS-0530 | As built: the Bash tool with persistence on |
| add | `#[cfg(test)]` module of the start code that resolves the storage directory › C001-TS-0948 | `@unit`: a new session, a resume of a valid UUID and persistence off, with the home resolver returning none |

## Preconditions

- C001-T-008, C001-T-019 and C001-T-031 done.
- 10-spec G2 approved again on 2026-12-03 for D-016 to D-018 (10-spec questions-log Rounds 27 and 28); 20-plan G3 approved again for this revision.

## Step outline (no production code)

0. **Schema copy first.** Copy the revised `transcript-record.schema.json` into `schemas/v1/`, byte-identical, as the first commit. The `metadata` job of every pull request fails until it lands (C001-T-008).
1. **Prompt record before the history (C001-IF-010 §1; architecture §6.2).** Move the append of the turn's user-message record before the message joins the history. A failed append ends the turn with `error_during_execution` and terminal reason `turn_setup_failed` (C001-REQ-0145). No model request is sent, and the message is in neither the history nor the transcript. The other `turn_setup_failed` causes (key helper, turn-start reload, proxy check, a new session's files) stay before this append.
2. **Storage directory first (C001-IF-010 §1; ERR-STO-001).** Resolve the storage directory at the start of every persisted session, before the settings load and before any resume, continue or fork step. Pass the home directory through a resolver that tests can replace. An unresolvable directory fails the start with `Error::Storage` (path `~/.oxigent`, source kind `NotFound`, message as ERR-STO-001 gives it). With persistence off, the same case is no error.
3. **Files of a new session at the first turn's setup (C001-IF-010 §1, §5; C001-REQ-0901, C001-REQ-0907).** After the turn-start reload and before the first request, create these in order: `projects/<key>/` with `project.json` when missing (§3), `sessions/`, the session lock, then the transcript with its `session_start` record.
   - Any failure ends the turn with `turn_setup_failed`, an errors list naming the path, and no request. The session stays open.
   - Each later setup retries while the transcript does not exist. It takes only the steps that have not succeeded. A held lock is not opened again (§5 "After a failed setup").
   - A turn whose setup could not create the transcript writes no `turn_end` record.
   - Key by working directory (C001-REQ-0906). Report the session ID at start in the init message and the handles (C001-REQ-0902).
4. **A file that is no transcript (C001-IF-010 §1, §4).** At the transcript's path, a file whose first line is not a complete `session_start` record (an empty file, or one holding only a cut line) is removed, and the transcript is created. A file that is a transcript is kept, also when the write of its `session_start` line reported an error.
5. **Cut line before each append (C001-IF-009; architecture §6.2).** Before each append, remove a final line without `\n` by truncating the file after its last `\n`, so the next record starts on its own line. A failure to remove it is a failed append. Append each completed message as one record off the session task (C001-REQ-0903). Write the metadata records (C001-REQ-0904) in the own format (C001-REQ-0905).
6. **CAP-01 harness default (critic CR-68).** The shared option builders of the CAP-01 scenario tests set persistence off unless a scenario says otherwise. C001-TS-01099 keeps its explicit Given (D-018). The session tests and C001-TS-0530 set persistence on.
7. **Tests.** Validate records against C001-IF-009. Add module-level checks:
   - a file left at the transcript's path is replaced, and a transcript is kept;
   - a lock taken before a failed transcript creation stays held, and the next setup does not reopen it;
   - a cut final line is removed before the next append;
   - the prompt record before the history: the test makes the transcript read-only after turn 1 (the read-only attribute on Windows, mode 0400 on Linux and macOS; the test does not run as root, as for C001-TS-0946), so the append of turn 2's prompt fails with `turn_setup_failed` and no request; it makes the transcript writable again before turn 3, whose request and transcript hold no turn 2 prompt. No production seam is added (critic CR-31; check (c) of C001-TC-068).

## Verification

- `cargo test -p oxigent-core --test transcript`
- `cargo test -p oxigent --test bash_env`
- `cargo test -p oxigent --lib` (C001-TS-0948 module)
- `cargo test --workspace` (the CAP-01 suites with persistence off by default)

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001, C001-DOD-005, C001-DOD-009); C001-TS-0908 without its compaction part
- [ ] Records validate against `transcript-record.schema.json`
- [ ] `schemas/v1/transcript-record.schema.json` is byte-identical to the revised spec file, and the `metadata` job passes
- [ ] The module-level checks of step 7 pass
- [ ] Every CAP-01 scenario test runs with persistence off unless its scenario sets it on, and no test writes `~/.oxigent`
- [ ] C001-TS-01099 (C001-T-117, done; its test changed under this task in `6b9b7b8`) still passes with its revised Given (D-018)
- [ ] Progress reported
