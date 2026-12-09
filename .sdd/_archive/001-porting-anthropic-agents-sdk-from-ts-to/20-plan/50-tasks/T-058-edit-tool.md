---
id: "C001-T-058"
title: "Edit tool, encodings and single-file shell reads"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-051, C001-T-057]
implements: [C001-REQ-0420, C001-REQ-0421, C001-REQ-0422, C001-REQ-0423, C001-REQ-0424, C001-REQ-0425, C001-REQ-0426, C001-REQ-0427, C001-REQ-0428, C001-REQ-0429, C001-REQ-0430, C001-REQ-0431]
satisfies_ac: []
verified_by: [C001-TS-0449, C001-TS-0450, C001-TS-0451, C001-TS-0452, C001-TS-0453, C001-TS-0454, C001-TS-0455, C001-TS-0456, C001-TS-0457, C001-TS-0458, C001-TS-0460, C001-TS-0461, C001-TS-0462, C001-TS-0463, C001-TS-0464, C001-TS-0465, C001-TS-0466, C001-TS-0467, C001-TS-0468, C001-TS-0469, C001-TS-0705]
components: [C001-COMP-011, C001-COMP-012]
risk_refs: []
estimate: L
report: { commit: 7dc8081, completed_at: 2026-12-01, notes: "Edit tool, encodings and single-file shell reads; CI green on cb66691" }
---

# C001-T-058 — Edit tool, encodings and single-file shell reads

## Intent

Replace a unique exact match or every occurrence on request; refuse a missing, ambiguous, empty or
no-op search string and a missing file; refuse files in other encodings but keep UTF-16 LE files in
their encoding; require a prior read by the model's rule, where a single-file shell read reported
by the Bash tool counts as a read.

- **Interfaces:** C001-IF-012 §6, §9; C001-IF-013 (Edit input).
- **Oracle:** C001-TS-0459 runs in C001-T-096.
- **Scenario from C001-T-042 (`60-test-plan.md` §8 rule 3, critic CR-12):** C001-TS-0705 checks the content written by Write and Edit in `acceptEdits`, so it runs here with both real tools (C001-TC-058).
- **DoD:** C001-DOD-004, C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/edit.rs` › Edit tool | Matching, replacement, encodings |
| modify | `crates/oxigent-tools/src/bash/mod.rs` › single-file read report | Uses the command model to detect `cat`-style reads of one file |
| add | `crates/oxigent-tools/tests/edit.rs` › tests | Every scenario |

## Preconditions

- C001-T-051 and C001-T-057 done.

## Step outline (no production code)

1. Replace a unique match (C001-REQ-0420) or all on request (C001-REQ-0421).
2. Refuse missing (C001-REQ-0422), ambiguous (C001-REQ-0423), no-op (C001-REQ-0424) and empty (C001-REQ-0425) cases and a missing file (C001-REQ-0426).
3. Refuse other encodings (C001-REQ-0427); keep UTF-16 LE with BOM (C001-REQ-0428).
4. Apply the prior-read rule (C001-REQ-0429, C001-REQ-0430); record single-file shell reads from the Bash tool (C001-REQ-0431).

## Verification

- `cargo test -p oxigent-tools --test edit`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-004, C001-DOD-007)
- [ ] Progress reported
