---
id: "C001-T-081"
title: "CLI json and JSON-lines output formats"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-008, C001-T-079]
implements: [C001-REQ-1206, C001-REQ-1207, C001-REQ-1208, C001-NFR-011]
satisfies_ac: []
verified_by: [C001-TS-1214, C001-TS-1215, C001-TS-1217, C001-TS-1218, C001-TS-1219, C001-TS-1220, C001-TS-1221, C001-TS-1222, C001-TS-1223, C001-TS-1225, C001-TS-1293, C001-TS-1259, C001-TS-1203, C001-TS-1209, C001-TS-1210]
components: [C001-COMP-015]
risk_refs: []
estimate: L
report: { commit: e48a65e, completed_at: 2026-12-05, notes: "15 entries of C001-TC-083 pass on the three platforms (CI 47515371811); TS-1216 to T-084, TS-1224 to T-085, stderr and <F> steps of TS-1215 and TS-1223 to T-087 (D-043); compaction-order fix in crates/oxigent-core/src/session/mod.rs: status cleared before the compact boundary (Q-compactorder-01; named in the alpha.6 CHANGELOG)" }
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
- **Moved to later tasks (D-043; Q-t081placement-01, 20-plan questions-log Round 11):** four scenarios have steps whose parts lie outside this task's `depends_on` closure (placement rule of `handoff.md`). Each now runs in the task that first has every part, as an extension of C001-TC-083 in `crates/oxigent-it/tests/cli_json.rs`:
  - C001-TS-1216 (a line-based conversation with a terminal in the `json` format) in C001-T-084;
  - C001-TS-1224 (the terminal permission prompt and the deny answer in the `json` format) in C001-T-085;
  - the standard-error steps of C001-TS-1215 ("standard error also holds the report of that result") and C001-TS-1223 ("standard error holds the settings warning and the error text") in C001-T-087, which builds the error report and the warning sink;
  - the exit-status step of C001-TS-1215 ("the process exits with status `<F>`") in C001-T-087, which builds the exit-code mapping (Q-ts1215exit-01, 20-plan questions-log Round 12), as C001-TS-1292 moved under D-042.

  Only the standard-output step of each stays here and passes (e48a65e): the one JSON object of C001-TS-1215, with its subtype, error flag, terminal reason and result text, and the "every line parses as one JSON object" step of both rows of C001-TS-1223. Both scenarios stay in `verified_by` for that step. C001-T-087 adds the exit-status assertion of C001-TS-1215, or sets it to the `<F>` of its mapping, in the test written here; this task changes no code for it. The task is accepted as built: e48a65e, CI 47515371811 green on the three platforms. It needs no further code change and is reported `done` once this revision is approved (G3).
- **NFR-011 runs (D-043):** this task validates every record of its own runs: single-turn runs with success, error result, permission denial and compaction. The line-based run of the C001-NFR-011 method is C001-TS-1216, validated in C001-T-084. The interrupted-turn run is a JSON-lines run interrupted with Ctrl+C, validated in C001-T-088. Both are extensions of C001-TC-083. C001-DOD-026 is complete only when C001-T-081, C001-T-084 and C001-T-088 are done.
- **Compaction order fix (Q-compactorder-01, 10-spec questions-log Round 40):** e48a65e, a commit of this task, changed the module of C001-T-074 (`crates/oxigent-core/src/session/mod.rs`, with its core test in `crates/oxigent-core/tests/compaction.rs`). The status message with the cleared status is now written before the compact-boundary message, as C001-TS-1219 states. That reverses the order shipped in `v0.1.0-alpha.5`. P-01 kept the fix ("Keep, name in CHANGELOG"). The alpha.6 CHANGELOG names the change (`75-rollout.md`, "C001-M-06 pre-release").
- **Size (critic CR-20):** L at 15 scenarios after D-043 (17 after D-042 and Q-clidenials-01, 15 after Round 8, 14 before). That is above the 12-scenario limit of M in the sizing rule of `10-strategy.md` §6. C001-TS-1215 and C001-TS-1223 count as whole scenarios although their standard-error steps, and the exit-status step of C001-TS-1215, run in C001-T-087. The estimate is unchanged. With the edge C001-T-081 → C001-T-084 (D-043), this task replaces C001-T-083 on the critical path of `40-work-breakdown.md`, which grows from 39.5 to 40.5 days in the dependency view. The calendar does not change, and the task is already built.
- **DoD:** C001-DOD-012, C001-DOD-026.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/output/json.rs` › json renderer | One record per turn |
| add | `crates/oxigent-cli/src/output/jsonl.rs` › JSON-lines renderer | One record per message |
| add | `crates/oxigent-it/tests/cli_json.rs` › binary tests and schema validation | Single-turn runs: success, error, denial, compaction. C001-TS-1215 and C001-TS-1223 with their standard-output steps only. C001-TS-1216 (C001-T-084), C001-TS-1224 (C001-T-085), the standard-error steps and the exit-status step of C001-TS-1215 (C001-T-087) and the interrupted run (C001-T-088) are added later (D-043, Q-ts1215exit-01) |
| modify | `crates/oxigent-it/tests/cli_args.rs` › binary tests (created by C001-T-078) | C001-TS-1259 with `mock-api`, no terminal and the output-format flag `json`; the one entry of `permission_denials` names `Bash`; the record validates against C001-IF-005 |
| modify | `crates/oxigent-it/tests/cli_single_turn.rs` › binary tests (created by C001-T-079) | C001-TS-1203: two processes started at the same time in one test folder, both exit statuses 0, two different session IDs; C001-TS-1209 and C001-TS-1210 (tests written by C001-T-079): runs with the output-format flag `json`, an empty `permission_denials` in each row of C001-TS-1209, exactly one entry naming `Bash` in C001-TS-1210, each record validated against C001-IF-005 |

## Preconditions

- C001-T-008 and C001-T-079 done.

## Step outline (no production code)

1. Render the json record per C001-IF-005 (C001-REQ-1206) and JSON-lines records per C001-IF-006 (C001-REQ-1207).
2. Route every warning and error to standard error in JSON formats (C001-REQ-1208).
3. Validate every captured record through the C001-T-008 harness in this task's runs of the C001-NFR-011 method (single-turn: success, error result, permission denial, compaction). Write C001-TS-1215 and C001-TS-1223 with their standard-output steps only (D-043, Q-ts1215exit-01).
4. Add C001-TS-1259 to `cli_args.rs`.
5. Add C001-TS-1203 to `cli_single_turn.rs`, and extend the C001-TS-1209 and C001-TS-1210 tests there with the output-format flag `json` and the `permission_denials` assertions, keeping their existing assertions.

## Verification

- `cargo test -p oxigent-it --test cli_json`
- `cargo test -p oxigent-it --test cli_args`
- `cargo test -p oxigent-it --test cli_single_turn`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012). C001-TS-1215 and C001-TS-1223 pass with their standard-output steps; C001-T-087 adds their standard-error steps and the exit-status step of C001-TS-1215 (D-043, Q-ts1215exit-01). C001-TS-1209 and C001-TS-1210 pass with their denial-list step read from `permission_denials` of the `json` result
- [ ] 100 % of the records captured by this task's runs validate (C001-DOD-026, completed by C001-T-084 and C001-T-088)
- [ ] Progress reported
