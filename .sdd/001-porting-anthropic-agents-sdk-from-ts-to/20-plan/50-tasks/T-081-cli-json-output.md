---
id: "C001-T-081"
title: "CLI json and JSON-lines output formats"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: blocked
depends_on: [C001-T-008, C001-T-079]
implements: [C001-REQ-1206, C001-REQ-1207, C001-REQ-1208, C001-NFR-011]
satisfies_ac: []
verified_by: [C001-TS-1214, C001-TS-1215, C001-TS-1216, C001-TS-1217, C001-TS-1218, C001-TS-1219, C001-TS-1220, C001-TS-1221, C001-TS-1222, C001-TS-1223, C001-TS-1224, C001-TS-1225, C001-TS-1293, C001-TS-1259, C001-TS-1203, C001-TS-1209, C001-TS-1210]
components: [C001-COMP-015]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: "blocked: D-043: TS-1216 needs T-084, TS-1224 needs T-085, the stderr steps of TS-1215 and TS-1223 need T-087; the other scenarios pass on 3 platforms (e48a65e, CI 47515371811)" }
---

# C001-T-081 — CLI json and JSON-lines output formats

## Intent

Write one JSON result per turn in the `json` format and stream the run's messages in the
JSON-lines format, keep standard output free of any non-JSON text in both, and validate 100 % of the
records of the scripted runs of C001-NFR-011 against the versioned schemas C001-IF-005 and
C001-IF-006.

- **Interfaces:** C001-IF-004 "Output"; C001-IF-005; C001-IF-006; C001-IF-003.
- **Flag scenario from C001-T-078:** C001-TS-1259 (a disallowed-tools flag `Bash(make)` over the allow rule `Bash(make)` of the user settings file, without a terminal) reads the denial list of the result, which only the `json` format shows (C001-IF-004 "Output"). The deny rule decides before the ask outcome, so the run needs no approval handler; this task is the first whose closure has the user settings file (C001-T-079) and the `json` result. It runs in `crates/oxigent-it/tests/cli_args.rs` as an extension of C001-TC-079.
- **Moved from C001-T-079 (D-042; Q-t079placement-01, 20-plan questions-log Round 8):** C001-TS-1203 (two one-shot runs with the output-format flag `json` at the same time in one folder) reads the session IDs of two `json` results, which only this task writes. It runs in `crates/oxigent-it/tests/cli_single_turn.rs` as the C001-T-081 extension of C001-TC-080.
- **Moved from C001-T-079 (Q-clidenials-01, 20-plan questions-log Round 10; critic CR-49):** C001-TS-1209 (an allow rule from each app layer applies; "the result lists no permission denial") and C001-TS-1210 (Claude Code's user settings file is not loaded; "the result lists one permission denial for "Bash"") read the denial list of the result, which only the `json` format shows (C001-IF-004 "Output"), as C001-TS-1259 does. C001-T-079 wrote their tests in `crates/oxigent-it/tests/cli_single_turn.rs` without that step; this task adds it to the same tests, as part of its C001-T-081 extension of C001-TC-080. The assertions already written (the file made or not, the error tool result, the exit status) stay.
- **Size (critic CR-20):** L (was M): 17 scenarios after D-042 and Q-clidenials-01 (15 after Round 8, 14 before), above the 12-scenario limit of M in the sizing rule of `10-strategy.md` §6; the estimate is unchanged. Off the critical path: it ends before C001-T-084, so C001-T-088 is not delayed (`40-work-breakdown.md`).
- **DoD:** C001-DOD-012, C001-DOD-026.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/output/json.rs` › json renderer | One record per turn |
| add | `crates/oxigent-cli/src/output/jsonl.rs` › JSON-lines renderer | One record per message |
| add | `crates/oxigent-it/tests/cli_json.rs` › binary tests and schema validation | Runs: single-turn, line-based, success, error, denial, interrupt, compaction |
| modify | `crates/oxigent-it/tests/cli_args.rs` › binary tests (created by C001-T-078) | C001-TS-1259 with `mock-api`, no terminal and the output-format flag `json`; the one entry of `permission_denials` names `Bash`; the record validates against C001-IF-005 |
| modify | `crates/oxigent-it/tests/cli_single_turn.rs` › binary tests (created by C001-T-079) | C001-TS-1203: two processes started at the same time in one test folder, both exit statuses 0, two different session IDs; C001-TS-1209 and C001-TS-1210 (tests written by C001-T-079): runs with the output-format flag `json`, an empty `permission_denials` in each row of C001-TS-1209, exactly one entry naming `Bash` in C001-TS-1210, each record validated against C001-IF-005 |

## Preconditions

- C001-T-008 and C001-T-079 done.

## Step outline (no production code)

1. Render the json record per C001-IF-005 (C001-REQ-1206) and JSON-lines records per C001-IF-006 (C001-REQ-1207).
2. Route every warning and error to standard error in JSON formats (C001-REQ-1208).
3. Validate every captured record through the C001-T-008 harness in the runs listed by C001-NFR-011.
4. Add C001-TS-1259 to `cli_args.rs`.
5. Add C001-TS-1203 to `cli_single_turn.rs`, and extend the C001-TS-1209 and C001-TS-1210 tests there with the output-format flag `json` and the `permission_denials` assertions, keeping their existing assertions.

## Verification

- `cargo test -p oxigent-it --test cli_json`
- `cargo test -p oxigent-it --test cli_args`
- `cargo test -p oxigent-it --test cli_single_turn`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012); C001-TS-1209 and C001-TS-1210 with their denial-list step read from `permission_denials` of the `json` result
- [ ] 100 % of the captured records validate (C001-DOD-026)
- [ ] Progress reported
