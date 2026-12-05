---
id: "C001-T-068"
title: "Session lookup, continue and session locks"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-027, C001-T-067]
implements: [C001-REQ-0908, C001-REQ-0909, C001-REQ-0910, C001-REQ-0918, C001-REQ-0919, C001-REQ-0920, C001-REQ-0928]
satisfies_ac: []
verified_by: [C001-TS-0912, C001-TS-0913, C001-TS-0914, C001-TS-0915, C001-TS-0923, C001-TS-0924, C001-TS-0925, C001-TS-0926, C001-TS-0927, C001-TS-0936, C001-TS-0937, C001-TS-0938]
components: [C001-COMP-007, C001-COMP-014]
risk_refs: [C001-RISK-030]
estimate: M
report: { commit: "8123315", completed_at: 2026-12-03, notes: "15 scenarios pass (TS-0912..0915, 0923..0927, 0936..0938 plus lock checks) in oxigent-it/tests/session_lookup.rs, not oxigent-core (they need query and Client); 5 lookup module checks in oxigent-core; workspace 1234 passed, clippy clean; SessionNotFound for a continue says 'in the primary working directory' since the error carries no directory field" }
---

# C001-T-068 — Session lookup, continue and session locks

## Intent

Find sessions: continue the most recent session of the directory (or start a new one when none
exists, or fail when the continue-only option is set), make continue and resume exclusive, find a
session ID in any working directory, report an unknown session ID, and refuse a session open
elsewhere through the OS file lock. Only files that are transcripts by the rule of C001-IF-010 §4
count.

- **Interfaces:** C001-IF-001 §10; C001-IF-010 §1, §4, §5; errors.md (session-not-found, session-in-use, ERR-STO-001).
- **D-017 revision (10-spec questions-log Rounds 27 and 28; critic CR-63, CR-64, CR-73, CR-75):** steps 1, 4 and 5 carry the code changes. A new session's lock, taken at the first turn's setup, is built by C001-T-067. This task takes the start lock of a resumed or continued session.
- **Order at start:** the storage directory is resolved before the lookup (C001-T-067 step 2). This task puts the lookup after that step, so C001-TS-0948 keeps passing.
- **Scenarios:** 12, unchanged. The storage failures at the start of a resume or continue (C001-TS-0946) run in C001-T-069, which has the interrupted-call append. This task checks the lock part at module level.
- **Oracle:** C001-TS-0939 runs in C001-T-096.
- **DoD:** C001-DOD-009.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/lookup.rs` › most recent and by ID | Search across project keys. A file counts only when it is a transcript by the C001-IF-010 §4 rule. An I/O failure of the search counts as no match |
| modify | `crates/oxigent/src/options.rs` › continue, resume, continue-only options | Exclusivity check |
| modify | `crates/oxigent/src/start.rs` › start steps of a resumed or continued session | After the storage directory and the lookup: take the session lock, whether persistence is on or off. A lock held elsewhere gives `Error::SessionInUse`. Any other lock-file I/O failure gives `Error::Storage` naming the file |
| add | `crates/oxigent-core/tests/session_lookup.rs` › tests | Every scenario including two processes; module-level checks of steps 1, 4 and 5 |

## Preconditions

- C001-T-027 and C001-T-067 done.

## Step outline (no production code)

1. **What counts as a transcript (C001-IF-010 §4; critic CR-73).** Judge each file from the file alone. A file is a transcript when its first line ends with `\n` and parses as a `session_start` record. A resume counts a file that is no transcript (an empty file included) as no match. A continue skips such a file. A file whose first line cannot be read counts as found, and the start then fails with `Error::TranscriptUnreadable` (ERR-SES-004).
2. Find the most recent transcript of the directory: latest modification time, ties broken by the larger file name (C001-REQ-0908). If none is found, start a new session (C001-REQ-0909), or fail when continue-only is set (C001-REQ-0928).
3. Reject continue with resume (C001-REQ-0910). Find an ID across all project keys, the project of the `cwd` option first (C001-REQ-0920). An unknown ID gives the typed error (C001-REQ-0918).
4. **I/O failures of the lookup (C001-IF-010 §4; critic CR-64).** A directory that cannot be listed, or a file whose metadata cannot be read, counts as no match. The lookup never fails with `Error::Storage`.
5. **Start lock of a resumed or continued session (C001-IF-010 §1, §5; Q-resumestorage-01; critic CR-63, CR-75).**
   - Take the session lock non-blocking at start, before any model request. This applies to a resume, or a continue that found its transcript, not forked, whether persistence is on or off.
   - A lock held elsewhere gives `Error::SessionInUse` for a resume and for a continue (C001-REQ-0919).
   - A lock file that cannot be opened, created or locked for another reason fails the start with `Error::Storage` naming the file (ERR-STO-001). A lock already taken is then released.
   - A fork source's lock is not taken (C001-T-070).

## Verification

- `cargo test -p oxigent-core --test session_lookup`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-009)
- [ ] Module-level checks pass for steps 1, 4 and 5: a non-transcript file at a resumed ID is no match; a continue skips a newer non-transcript file; an unlistable directory is no match; a held lock fails a continue with session-in-use; a lock-file I/O failure gives `Error::Storage`; the lock is taken with persistence off
- [ ] C001-TS-0948 (C001-T-067) still passes with the lookup in place
- [ ] Progress reported
