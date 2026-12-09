---
id: "C001-T-055"
title: "Read tool: paths, line numbers, paging, decoding and refusals"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-022, C001-T-041]
implements: [C001-REQ-0401, C001-REQ-0402, C001-REQ-0403, C001-REQ-0408, C001-REQ-0409, C001-REQ-0410, C001-REQ-0411, C001-REQ-0412, C001-REQ-0413]
satisfies_ac: []
verified_by: [C001-TS-0401, C001-TS-0402, C001-TS-0403, C001-TS-0404, C001-TS-0405, C001-TS-0406, C001-TS-0407, C001-TS-0408, C001-TS-0409, C001-TS-0419, C001-TS-0420, C001-TS-0421, C001-TS-0422, C001-TS-0423, C001-TS-0424, C001-TS-0425, C001-TS-0426, C001-TS-0427, C001-TS-0428, C001-TS-0429, C001-TS-03008]
components: [C001-COMP-011]
risk_refs: []
estimate: L
report: { commit: 32e9d17, completed_at: 2026-12-01, notes: "Read tool base behaviour and read state; green in CI (be1455d); TS-0402 rows for Write/Edit/Glob/Grep run with those tools" }
---

# C001-T-055 — Read tool: paths, line numbers, paging, decoding and refusals

## Intent

Implement the Read tool's base behaviour of C001-IF-012 §4: resolve relative paths against the
working directory, return text with line numbers, page with offset and limit, report an empty file
and an offset past the end, refuse directories and binary files (published extension list), decode
text content with U+FFFD for invalid sequences, and report a missing file. Record read state per
canonical path for Write and Edit.

- **Interfaces:** C001-IF-012 §4; C001-IF-013 (Read input).
- **Scenario from C001-T-020 (`60-test-plan.md` §8, critic CR-12):** C001-TS-03008 calls the built-in Read tool through the session, so it runs here (C001-TC-055).
- **DoD:** C001-DOD-003, C001-DOD-004, C001-DOD-034 (binary-extension list feeds the docs).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/read/mod.rs` › Read tool | Definition, description, input, output |
| add | `crates/oxigent-tools/src/read_state.rs` › read state per canonical path | Shared with Write and Edit |
| add | `crates/oxigent-tools/tests/read.rs` › tests | Every scenario; C001-TS-03008 through the session with the mocked model client |

## Preconditions

- C001-T-022 and C001-T-041 done.

## Step outline (no production code)

1. Resolve paths (C001-REQ-0401) and read off the session task.
2. Format lines with numbers (C001-REQ-0402); page (C001-REQ-0403); empty file and offset past end (C001-REQ-0408, C001-REQ-0409).
3. Refuse directories (C001-REQ-0410) and binary files by extension list and content sniff (C001-REQ-0411); report missing files (C001-REQ-0413).
4. Decode text per C001-REQ-0412.
5. Record the read with content hash and modification time.

## Verification

- `cargo test -p oxigent-tools --test read`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-003, C001-DOD-004)
- [ ] Progress reported
