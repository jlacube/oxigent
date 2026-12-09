---
id: "C001-T-079"
title: "CLI single-turn run, text output, settings layers and environment variables"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-029, C001-T-036, C001-T-066, C001-T-072, C001-T-077, C001-T-078]
implements: [C001-REQ-1201, C001-REQ-1202, C001-REQ-1203, C001-REQ-1204, C001-REQ-1205, C001-REQ-0810, C001-REQ-1241, C001-REQ-1247, C001-REQ-1230]
satisfies_ac: []
verified_by: [C001-TS-1201, C001-TS-1202, C001-TS-1204, C001-TS-1206, C001-TS-1207, C001-TS-1212, C001-TS-1213, C001-TS-0811, C001-TS-1305, C001-TS-1306, C001-TS-1307, C001-TS-1322, C001-TS-1323, C001-TS-1250, C001-TS-1251, C001-TS-1256, C001-TS-1261]
components: [C001-COMP-015]
risk_refs: []
estimate: L
report: { commit: c02ac3d, completed_at: 2026-12-05, notes: "17 entries pass on Linux, macOS, Windows (CI 47513033946): TS-1201, 1202, 1204, 1206, 1207, 1212, 1213, 0811, 1305, 1306 (tool-result step), 1307 (win empty and unix rows), 1322 (4 rows), 1323 in cli_single_turn.rs; TS-1250, 1251, 1256, 1261 in cli_args.rs; TS-1306 test renamed nogitbash_ (CR-50) and passes in win-nogb; TS-1322/1323 check the connector fact by the proxy request count (Q-connectorrecords-01): proxy rows route no docs address so a direct attempt is refused, 1 proxy request; direct rows 0; red: all failed on the T-078 binary; TS-1209/1210 tests written without the json denial step (T-081); harness fixes: OXIGENT_TEST_CONNECTOR names a table file, developer proxy/Git Bash/WebFetch variables removed; commits 9c15103 3cad978 c02ac3d" }
---

# C001-T-079 — CLI single-turn run, text output, settings layers and environment variables

## Intent

Run a prompt argument as a single-turn run on `Client` with the preset system prompt and all three
settings sources, print the result text in the text format, fail clearly without a credential, take
the Git Bash path from `OXIGENT_GIT_BASH_PATH` and the WebFetch proxy opt-in from
`OXIGENT_WEBFETCH_PROXY`. The app uses only `oxigent` and `oxigent-protocol` and creates its own
multi-thread runtime.

- **Interfaces:** C001-IF-004 "Commands", "Output"; C001-IF-001.
- **Constraints:** C001-CON-13, C001-CON-15.
- **Flag scenarios from C001-T-078:** C001-TS-1250 (model flag in the first request), C001-TS-1251 (model flag over the user settings file), C001-TS-1256 (`bypassPermissions` with the opt-in flag runs a Bash call without a terminal, exit 0) and C001-TS-1261 (max turns `2`, a Read call then `end_turn`, exit 0) need a single-turn run, the built-in tools and exit 0 on success; this task is the first whose closure has them. C001-TS-1261 also needs the max-turns limit of C001-T-029, which reaches this task through the edge C001-T-029 → C001-T-079. They run in `crates/oxigent-it/tests/cli_args.rs` as extensions of C001-TC-079.
- **Scenarios moved out (D-042; Q-t079placement-01, 20-plan questions-log Round 8):** C001-TS-1203 runs in C001-T-081, C001-TS-1205 and C001-TS-1208 in C001-T-084, C001-TS-1292 and C001-TS-1211 in C001-T-087. Their steps need the `json` format, the line-based conversation, or the error report and warning sink on standard error, which those tasks build outside this task's `depends_on` closure (placement rule, `60-test-plan.md` head and §8). C001-TS-1306 stays here for its tool-result step (the shell-not-found result naming the path), which passes on the code as built; its start-up warning step is checked by C001-T-087. This task builds no part of the stderr sink of C001-T-087. C001-TS-1209 and C001-TS-1210 run in C001-T-081 (Q-clidenials-01, 20-plan questions-log Round 10; critic CR-49): their step "the result lists … permission denial" reads the denial list of the result, which only the `json` format of C001-T-081 shows (C001-IF-004 "Output"), as for C001-TS-1259. Their tests stay in `cli_single_turn.rs` as written here (the file made or not, the error tool result, the exit status); C001-T-081 adds the `json` reading to them.
- **C001-TS-1306 in `win-nogb` (critic CR-50):** the test of C001-TS-1306 as built (`mod windows` › `cli_ts_1306_a_variable_naming_no_file_gives_the_shell_not_found_result`) has no `nogitbash_` prefix, so the `win-nogb` job, which runs only the tests whose name contains `nogitbash_`, never runs it. Before this task is reported done, the implementer renames it so that its name starts with `nogitbash_` (convention of `system_prompt.rs`: `nogitbash_ts_<nnnn>_…`), `#[cfg(windows)]` kept (step 5). This is a test-only code change; no production code changes.
- **Connector fact of C001-TS-1322 and C001-TS-1323 (Q-connectorrecords-01, Round 8):** the binary runs in its own process, so the test cannot read its test-connector records. The "test connector records" steps are asserted through the request count of the forwarding test proxy: 1 on the proxy rows, 0 on the direct rows. C001-ADR-009 point 6 is unchanged.
- **Record correction (2026-12-06, D-046 revision; Needs check (b) of `60-test-plan.md` §8, §11 item 78):** `implements` adds C001-REQ-1230 because single-turn runs exit with status 0 since this task (C001-TS-1201, C001-TS-1261), which rows 1 and 2 of C001-TS-1330 (C001-T-088) need; C001-T-087 keeps C001-REQ-1230 for the full exit-code mapping. No code or scenario changes.
- **Size:** L (17 scenarios after D-042 and Q-clidenials-01, inside the 13-to-24 band of the sizing rule of `10-strategy.md` §6; the estimate is unchanged).
- **DoD:** C001-DOD-012, C001-DOD-028.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/main.rs` › runtime and dispatch | Multi-thread runtime, exit code mapping entry |
| add | `crates/oxigent-cli/src/run.rs` › single-turn run | Options from `CliArgs` and environment |
| add | `crates/oxigent-cli/src/output/text.rs` › text renderer | Result text to standard output |
| add | `crates/oxigent-it/tests/cli_single_turn.rs` › binary tests | Every scenario except the flag scenarios; the `windows-no-gitbash` case C001-TS-1306 in the `nogitbash_` group (`#[cfg(windows)]`, run in `win-nogb`); the tests of C001-TS-1209 and C001-TS-1210 without the denial-list step; C001-T-081, C001-T-084 and C001-T-087 add the D-042 scenarios and steps to this file later |
| modify | `crates/oxigent-it/tests/cli_args.rs` › binary tests (created by C001-T-078) | C001-TS-1250, C001-TS-1251, C001-TS-1256 and C001-TS-1261 with `mock-api` and no terminal |

## Preconditions

- C001-T-029, C001-T-036, C001-T-066, C001-T-072, C001-T-077 and C001-T-078 done.

## Step outline (no production code)

1. Build options: preset prompt (C001-REQ-1203), settings sources user, project, local (C001-REQ-1204, C001-REQ-0810), Git Bash path (C001-REQ-1241), WebFetch proxy opt-in (C001-REQ-1247); pass the model, permission mode and max-turns values of `CliArgs` to the SDK options unchanged.
2. Run one turn (C001-REQ-1201) and print the result text unescaped on standard output (C001-REQ-1202).
3. Map the missing-credential error to the CLI message and exit code (C001-REQ-1205).
4. Add C001-TS-1250, C001-TS-1251, C001-TS-1256 and C001-TS-1261 to `cli_args.rs`: the first request's model read from the mock, the user settings file under the test home, the `build` directory gone after the Bash call, and exit status 0.
5. Before reporting done (critic CR-50): rename the C001-TS-1306 test in `cli_single_turn.rs` so that its name starts with `nogitbash_`, `#[cfg(windows)]` kept, and confirm that the `win-nogb` job runs it and that its tool-result step passes there. Leave the tests of C001-TS-1209 and C001-TS-1210 as written; their denial-list step is added by C001-T-081.

## Verification

- `cargo test -p oxigent-it --test cli_single_turn`
- `cargo test -p oxigent-it --test cli_args`
- On the `win-nogb` runner: `python scripts/ci/run_filtered_tests.py nogitbash_ --workspace` lists and passes the C001-TS-1306 test

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012); for C001-TS-1306 the tool-result step, in `win-nogb` under its `nogitbash_` name (its warning step counts in C001-T-087); C001-TS-1322 and C001-TS-1323 by the proxy request count (Q-connectorrecords-01)
- [ ] The C001-TS-1306 test carries the `nogitbash_` prefix (critic CR-50)
- [ ] The metadata check confirms the cli crate's workspace dependencies (C001-DOD-028)
- [ ] Progress reported
