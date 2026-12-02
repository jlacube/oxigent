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
verified_by: [C001-TS-0901, C001-TS-0902, C001-TS-0903, C001-TS-0904, C001-TS-0905, C001-TS-0906, C001-TS-0907, C001-TS-0908, C001-TS-0909, C001-TS-0910, C001-TS-0911, C001-TS-01088, C001-TS-01089, C001-TS-0530]
components: [C001-COMP-007]
risk_refs: []
estimate: L
report: { commit: 6b9b7b8, completed_at: null, notes: "blocked: built and passing except C001-TS-0906/0909 (resume) and the compaction row of C001-TS-0908; waiting for the spec revision of D-016, D-017 and D-018 (answered by P-01 2026-12-02)" }
---

# C001-T-067 — Session transcripts: creation, append and session metadata

## Intent

Create one JSON-lines transcript per new session under `projects/<key>/sessions/<id>.jsonl`
(owner-only), report the session ID, append each completed message as one record written whole,
record the metadata resume needs (working directory, model, mode, system prompt, totals), and keep
the own record format of C001-IF-009. A record is complete or absent after a kill (C001-NFR-008).

- **Interfaces:** C001-IF-009 (`transcript-record.schema.json`); C001-IF-010 §2 to §4.
- **Scenarios moved here (`60-test-plan.md` §8, critic CR-12):** C001-TS-01088 and C001-TS-01089 (from C001-T-018) need session persistence, and C001-TS-0530 (from C001-T-053) searches the session transcript for a Bash `env` value; all three run in C001-TC-068. With 14 scenarios the estimate is L (was M, critic CR-14).
- **DoD:** C001-DOD-001, C001-DOD-005, C001-DOD-009, C001-DOD-023 (feeds), C001-DOD-034 (format doc feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/transcript.rs` › transcript writer | Append with one `write_all` per record plus newline, flush per record |
| add | `crates/oxigent-core/src/store/record.rs` › record types | C001-IF-009 shapes |
| add | `crates/oxigent-core/tests/transcript.rs` › tests and schema validation | Every scenario; C001-TS-01088, C001-TS-01089 with the recording diagnostics sink; C001-TS-0530 with the Bash tool |

## Preconditions

- C001-T-008, C001-T-019 and C001-T-031 done.

## Step outline (no production code)

1. Create the transcript and its directories owner-only at session start (C001-REQ-0901, C001-REQ-0907); key by working directory (C001-REQ-0906).
2. Report the session ID in the init message and the handles (C001-REQ-0902).
3. Append each completed message as one record off the session task (C001-REQ-0903); a partially written last line is ignored on read.
4. Write metadata records (C001-REQ-0904) in the own format (C001-REQ-0905).
5. Validate records against C001-IF-009 in tests.

## Verification

- `cargo test -p oxigent-core --test transcript`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001, C001-DOD-005, C001-DOD-009)
- [ ] Records validate against `transcript-record.schema.json`
- [ ] Progress reported
