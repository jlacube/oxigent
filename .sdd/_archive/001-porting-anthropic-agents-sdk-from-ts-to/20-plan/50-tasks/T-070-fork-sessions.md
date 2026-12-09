---
id: "C001-T-070"
title: "Fork sessions"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-068]
implements: [C001-REQ-0921, C001-REQ-0922, C001-REQ-0923, C001-REQ-0924]
satisfies_ac: []
verified_by: [C001-TS-0928, C001-TS-0929, C001-TS-0930, C001-TS-0931]
components: [C001-COMP-007, C001-COMP-014]
risk_refs: [C001-RISK-030]
estimate: M
report: { commit: cf80388, completed_at: 2026-12-03, notes: "Fork reads the original once read-only without its lock (store/fork.rs); the fork's transcript gets session_start with forked_from, the copied records with session_id rewritten, then any interrupted result, at the first turn's setup; a partial copy is completed at the next setup without duplicates; TS-0928..0931 plus the fork rows of TS-0920/0941/0944/0945 in oxigent-it/tests/resume.rs (facade needed), module checks in oxigent-core/tests/fork.rs; TS-0929 compares bytes instead of SHA-256 (equivalent); fork of a session with a dangling call writes the interrupted result to the fork (spec silent); TS-0918 CI fix (canonical recorded cwd); workspace 1265 passed, clippy clean" }
---

# C001-T-070 — Fork sessions

## Intent

Fork a resumed or continued session into a new session ID, leaving the original transcript
unchanged; refuse fork without a session to fork; allow forking a session that is open elsewhere
(read without taking its lock). The fork's transcript and its copy of the original's records are
written at the first turn's setup, like every new session's files.

- **Interfaces:** C001-IF-001 §10; C001-IF-010 §1, §4, §5; C001-IF-009.
- **D-017 revision (10-spec questions-log Round 27; critic CR-61, CR-69):** a fork's new session creates its files at the first turn's setup (C001-IF-010 §1, §4 "Fork"). This uses the setup of C001-T-067: `sessions/`, the session lock, the transcript with its `session_start` record carrying `forked_from`, then the copied records. A setup whose copy stays partial is retried at the next setup for the missing records only.
- **Estimate:** raised from S to M by this revision. The work adds the copy at setup, the retry of a partial copy and module-level tests of both, beyond the 4 scenarios.
- **Residual point (not decided here):** the spec does not say what holds for a fork whose session is closed, cancelled or killed before a later setup retries a partial copy. Its transcript then exists but lacks some of the original's records, and no later setup completes it (C001-IF-010 §1 limits the retry to the session's own later turns). The task builds nothing for this case. If a test or a review needs a behaviour, raise a defect against C001-IF-010 §1 (`handoff.md` rule "Do not change requirements"). C001-RISK-030 records it.
- **DoD:** C001-DOD-009.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/fork.rs` › fork | At start: read the complete lines of the original, opened read-only, without its lock. At the first turn's setup: write the new `session_start` record with `forked_from`, then the copied records with `session_id` rewritten. A later setup appends only the records not yet copied, after the cut final line is removed |
| modify | `crates/oxigent-core/src/session/mod.rs` › setup of a new session's files | A fork's setup is complete only when every record to copy is written (C001-IF-010 §1) |
| modify | `crates/oxigent/src/options.rs` › fork option validation | Needs resume or continue |
| add | `crates/oxigent-core/tests/fork.rs` › tests | Every scenario; module-level checks of the setup-time copy and of a partial copy completed at the next setup |

## Preconditions

- C001-T-068 done (C001-T-067 through it).

## Step outline (no production code)

1. At start, read the original: the complete lines present at that moment, with the file opened read-only and its lock not taken (C001-REQ-0924; C001-IF-010 §4 "Fork"). The new session keeps the recorded directory as its working directory. The original file stays byte-identical (C001-REQ-0922).
2. At the first turn's setup, create the fork's files through the setup of C001-T-067: `sessions/` of the recorded directory's project, the session lock, then the transcript. The transcript gets a new `session_start` record with `forked_from`, followed by the copied records with `session_id` rewritten (C001-REQ-0921; C001-IF-010 §1, §4).
3. When the copy stays partial, the turn ends as a failed setup does (C001-IF-010 §1). A later setup keeps the transcript and the held lock. It removes a cut final line and appends only the records not yet copied.
4. Validate that fork has a session to fork (C001-REQ-0923).

## Verification

- `cargo test -p oxigent-core --test fork`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-009)
- [ ] Module-level checks pass: no fork file exists before the first turn's setup; a partial copy is completed at the next setup without duplicated records
- [ ] Progress reported
