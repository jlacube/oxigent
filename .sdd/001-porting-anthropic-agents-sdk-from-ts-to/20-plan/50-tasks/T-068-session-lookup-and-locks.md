---
id: "C001-T-068"
title: "Session lookup, continue and session locks"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: todo
depends_on: [C001-T-027, C001-T-067]
implements: [C001-REQ-0908, C001-REQ-0909, C001-REQ-0910, C001-REQ-0918, C001-REQ-0919, C001-REQ-0920, C001-REQ-0928]
satisfies_ac: []
verified_by: [C001-TS-0912, C001-TS-0913, C001-TS-0914, C001-TS-0915, C001-TS-0923, C001-TS-0924, C001-TS-0925, C001-TS-0926, C001-TS-0927, C001-TS-0936, C001-TS-0937, C001-TS-0938]
components: [C001-COMP-007, C001-COMP-014]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-068 — Session lookup, continue and session locks

## Intent

Find sessions: continue the most recent session of the directory (or start a new one when none
exists, or fail when the continue-only option is set), make continue and resume exclusive, find a
session ID in any working directory, report an unknown session ID, and refuse a session open
elsewhere through the OS file lock.

- **Interfaces:** C001-IF-001 §10; C001-IF-010 §4, §5; errors.md (session-not-found, session-in-use).
- **Oracle:** C001-TS-0939 runs in C001-T-096.
- **DoD:** C001-DOD-009.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/lookup.rs` › most recent and by ID | Search across project keys |
| modify | `crates/oxigent/src/options.rs` › continue, resume, continue-only options | Exclusivity check |
| add | `crates/oxigent-core/tests/session_lookup.rs` › tests | Every scenario including two processes |

## Preconditions

- C001-T-027 and C001-T-067 done.

## Step outline (no production code)

1. Find the most recent transcript of the directory (C001-REQ-0908); none starts a new session (C001-REQ-0909) unless continue-only is set (C001-REQ-0928).
2. Reject continue with resume (C001-REQ-0910).
3. Find an ID across all project keys (C001-REQ-0920); unknown gives the typed error (C001-REQ-0918).
4. Take the session lock non-blocking; held elsewhere gives session-in-use (C001-REQ-0919).

## Verification

- `cargo test -p oxigent-core --test session_lookup`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-009)
- [ ] Progress reported
