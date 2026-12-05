---
id: "C001-T-074"
title: "Client-side compaction: summary request, status, boundary and transcript record"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-015, C001-T-026, C001-T-067, C001-T-072]
implements: [C001-REQ-1001, C001-REQ-1003, C001-REQ-1004, C001-REQ-1005, C001-REQ-1010]
satisfies_ac: []
verified_by: [C001-TS-1001, C001-TS-1002, C001-TS-1003, C001-TS-1004, C001-TS-1009, C001-TS-1010, C001-TS-1011, C001-TS-1012, C001-TS-1013, C001-TS-1014, C001-TS-1015, C001-TS-1016, C001-TS-1033, C001-TS-1034, C001-TS-1035, C001-TS-0908]
components: [C001-COMP-008]
risk_refs: [C001-RISK-008]
estimate: L
report: { commit: af39e70, completed_at: 2026-12-04, notes: "context/compact.rs plus session compact(): context account per agent-loop response, compaction before the next request at the threshold (mid-turn and next turn), summary request to the current model with the session prefix and the versioned compaction prompt (prompts/compaction.md, compaction/1), history replaced by summary plus tail (latest user message with the call it answers), status compacting then cleared, boundary auto with pre_tokens, compaction record; restore rebuilds the same tail at a compaction record (unit test of T-069 and TS-0917 updated for the tail rule and the summary preface); also built the triggers of REQ-1011 (prompt-too-long rejection, compact once and resend) and REQ-1012 (window-exceeded stop) needed by TS-1014/1016, and the endings prompt_too_long and api_error on summary failure, leaving T-076 the refill breaker and its scenarios; scenarios use the echo fixture tool, beta header covered by oxigent-model auth.rs; workspace 1349 passed, clippy clean" }
---

# C001-T-074 — Client-side compaction

## Intent

When the context size reaches the effective threshold, report the `compacting` status, summarise
the history through a Messages API summary request with the compaction prompt (written from
scratch, versioned), replace the history, emit and record a compact-boundary message, clear the
status and continue with the next request.

- **Interfaces:** C001-IF-014 §3; C001-IF-002 §4; C001-IF-009; `60-architecture/sequences/compaction.md`.
- **Threshold scenarios (`60-test-plan.md` §8 and §11 item 39, critic CR-12 and CR-14):** the scenarios of the context account of C001-T-026 (C001-TS-1005 to C001-TS-1008, C001-TS-1048 to C001-TS-1055) observe a summary request, which this task sends; they form the extension of C001-TC-024 and run in C001-T-124, which depends on this task, so that this task stays within the L cap with its own 15 scenarios.
- **C001-TS-0908, compaction-summary part only (D-016, Q-sessionscenarios-01):** C001-T-067 runs C001-TS-0908 without the compaction summary. This task runs the part it lacks: a session whose turns include a compaction summary, and every transcript line, the `compaction` record included, parses as one object valid against `transcript-record.schema.json`. It runs in the test case that `60-test-plan.md` §12 names. With it the task holds 16 scenarios, within L.
- **DoD:** C001-DOD-010, C001-DOD-036 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/context/compact.rs` › compaction flow | Trigger, summary request, history replacement |
| add | `crates/oxigent-core/prompts/compaction.md` › versioned compaction prompt | Version header |
| add | `crates/oxigent-core/tests/compaction.rs` › tests with the mocked model client | Every scenario; the compaction-summary part of C001-TS-0908 with the schema validation of C001-T-008 |

## Preconditions

- C001-T-015, C001-T-026, C001-T-067 and C001-T-072 done.

## Step outline (no production code)

1. Check the threshold after each response (C001-REQ-1001).
2. Emit the status message `compacting` and clear it after (C001-REQ-1004).
3. Send the summary request with retry and replace the history with the summary (C001-REQ-1003).
4. Emit the compact-boundary message (C001-REQ-1005) and write its record (C001-REQ-1010).
5. Golden test on the compaction prompt's version identifier.
6. Validate every line of a transcript that holds a compaction summary against `transcript-record.schema.json` (the compaction-summary part of C001-TS-0908). The records go through the transcript append of C001-T-067.

## Verification

- `cargo test -p oxigent-core --test compaction`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-010); C001-TS-0908 for its compaction-summary part
- [ ] The test files of C001-T-067 that cover C001-TS-0908 still pass
- [ ] Progress reported
