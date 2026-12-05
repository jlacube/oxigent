---
id: "C001-T-079"
title: "CLI single-turn run, text output, settings layers and environment variables"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: blocked
depends_on: [C001-T-029, C001-T-036, C001-T-066, C001-T-072, C001-T-077, C001-T-078]
implements: [C001-REQ-1201, C001-REQ-1202, C001-REQ-1203, C001-REQ-1204, C001-REQ-1205, C001-REQ-0810, C001-REQ-1241, C001-REQ-1247]
satisfies_ac: []
verified_by: [C001-TS-1201, C001-TS-1202, C001-TS-1203, C001-TS-1204, C001-TS-1205, C001-TS-1206, C001-TS-1207, C001-TS-1208, C001-TS-1209, C001-TS-1210, C001-TS-1211, C001-TS-1212, C001-TS-1213, C001-TS-1292, C001-TS-0811, C001-TS-1305, C001-TS-1306, C001-TS-1307, C001-TS-1322, C001-TS-1323, C001-TS-1250, C001-TS-1251, C001-TS-1256, C001-TS-1261]
components: [C001-COMP-015]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: "blocked: D-042: TS-1203, TS-1205, TS-1208, TS-1292, TS-1211 and the TS-1306 warning need parts of T-081, T-084, T-087; the other 18 scenarios pass on 3 platforms (9c15103, 3cad978, CI 47507427879)" }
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
- **Size:** L (24 scenarios, the top of L in the sizing rule of `10-strategy.md` §6; no further scenario fits).
- **DoD:** C001-DOD-012, C001-DOD-028.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/main.rs` › runtime and dispatch | Multi-thread runtime, exit code mapping entry |
| add | `crates/oxigent-cli/src/run.rs` › single-turn run | Options from `CliArgs` and environment |
| add | `crates/oxigent-cli/src/output/text.rs` › text renderer | Result text to standard output |
| add | `crates/oxigent-it/tests/cli_single_turn.rs` › binary tests | Every scenario except the flag scenarios, `windows-no-gitbash` cases in that job |
| modify | `crates/oxigent-it/tests/cli_args.rs` › binary tests (created by C001-T-078) | C001-TS-1250, C001-TS-1251, C001-TS-1256 and C001-TS-1261 with `mock-api` and no terminal |

## Preconditions

- C001-T-029, C001-T-036, C001-T-066, C001-T-072, C001-T-077 and C001-T-078 done.

## Step outline (no production code)

1. Build options: preset prompt (C001-REQ-1203), settings sources user, project, local (C001-REQ-1204, C001-REQ-0810), Git Bash path (C001-REQ-1241), WebFetch proxy opt-in (C001-REQ-1247); pass the model, permission mode and max-turns values of `CliArgs` to the SDK options unchanged.
2. Run one turn (C001-REQ-1201) and print the result text unescaped on standard output (C001-REQ-1202).
3. Map the missing-credential error to the CLI message and exit code (C001-REQ-1205).
4. Add C001-TS-1250, C001-TS-1251, C001-TS-1256 and C001-TS-1261 to `cli_args.rs`: the first request's model read from the mock, the user settings file under the test home, the `build` directory gone after the Bash call, and exit status 0.

## Verification

- `cargo test -p oxigent-it --test cli_single_turn`
- `cargo test -p oxigent-it --test cli_args`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)
- [ ] The metadata check confirms the cli crate's workspace dependencies (C001-DOD-028)
- [ ] Progress reported
