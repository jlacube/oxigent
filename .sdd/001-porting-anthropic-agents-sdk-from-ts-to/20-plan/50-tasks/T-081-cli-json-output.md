---
id: "C001-T-081"
title: "CLI json and JSON-lines output formats"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-008, C001-T-079]
implements: [C001-REQ-1206, C001-REQ-1207, C001-REQ-1208, C001-NFR-011]
satisfies_ac: []
verified_by: [C001-TS-1214, C001-TS-1215, C001-TS-1216, C001-TS-1217, C001-TS-1218, C001-TS-1219, C001-TS-1220, C001-TS-1221, C001-TS-1222, C001-TS-1223, C001-TS-1224, C001-TS-1225, C001-TS-1293, C001-TS-1259]
components: [C001-COMP-015]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-081 — CLI json and JSON-lines output formats

## Intent

Write one JSON result per turn in the `json` format and stream the run's messages in the
JSON-lines format, keep standard output free of any non-JSON text in both, and validate 100 % of the
records of the scripted runs of C001-NFR-011 against the versioned schemas C001-IF-005 and
C001-IF-006.

- **Interfaces:** C001-IF-004 "Output"; C001-IF-005; C001-IF-006; C001-IF-003.
- **Flag scenario from C001-T-078:** C001-TS-1259 (a disallowed-tools flag `Bash(make)` over the allow rule `Bash(make)` of the user settings file, without a terminal) reads the denial list of the result, which only the `json` format shows (C001-IF-004 "Output"). The deny rule decides before the ask outcome, so the run needs no approval handler; this task is the first whose closure has the user settings file (C001-T-079) and the `json` result. It runs in `crates/oxigent-it/tests/cli_args.rs` as an extension of C001-TC-079.
- **Size (critic CR-20):** L (was M): 14 scenarios, above the 12-scenario limit of M in the sizing rule of `10-strategy.md` §6. Off the critical path: it ends before C001-T-084, so C001-T-088 is not delayed (`40-work-breakdown.md`).
- **DoD:** C001-DOD-012, C001-DOD-026.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/output/json.rs` › json renderer | One record per turn |
| add | `crates/oxigent-cli/src/output/jsonl.rs` › JSON-lines renderer | One record per message |
| add | `crates/oxigent-it/tests/cli_json.rs` › binary tests and schema validation | Runs: single-turn, line-based, success, error, denial, interrupt, compaction |
| modify | `crates/oxigent-it/tests/cli_args.rs` › binary tests (created by C001-T-078) | C001-TS-1259 with `mock-api`, no terminal and the output-format flag `json`; the one entry of `permission_denials` names `Bash`; the record validates against C001-IF-005 |

## Preconditions

- C001-T-008 and C001-T-079 done.

## Step outline (no production code)

1. Render the json record per C001-IF-005 (C001-REQ-1206) and JSON-lines records per C001-IF-006 (C001-REQ-1207).
2. Route every warning and error to standard error in JSON formats (C001-REQ-1208).
3. Validate every captured record through the C001-T-008 harness in the runs listed by C001-NFR-011.
4. Add C001-TS-1259 to `cli_args.rs`.

## Verification

- `cargo test -p oxigent-it --test cli_json`
- `cargo test -p oxigent-it --test cli_args`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)
- [ ] 100 % of the captured records validate (C001-DOD-026)
- [ ] Progress reported
