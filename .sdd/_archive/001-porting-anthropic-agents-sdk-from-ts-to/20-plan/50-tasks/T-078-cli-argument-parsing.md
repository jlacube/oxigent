---
id: "C001-T-078"
title: "CLI argument parsing, option flags and usage errors"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-037, C001-T-077]
implements: [C001-REQ-1221, C001-REQ-1222, C001-REQ-1223, C001-REQ-1224, C001-REQ-1225, C001-REQ-1226, C001-REQ-1235]
satisfies_ac: []
verified_by: [C001-TS-1254, C001-TS-1255, C001-TS-1262, C001-TS-1264, C001-TS-1282, C001-TS-1309]
components: [C001-COMP-015]
risk_refs: []
estimate: M
report: { commit: db7de2f, completed_at: 2026-12-05, notes: "lexopt parse step (src/args.rs) to Command or UsageError with ERR-CLI code and values, clap-layout ERR-CLI-001, ERR-CLI-002/005 texts, star check on --allowed-tools only; help.rs from the IF-004 synopsis (test reads the spec file); main.rs post-parse checks (--cwd exists, -i and missing prompt need a terminal or text); tests/args.rs 22 pass; cli_args.rs TS-1254/1255/1262/1264/1282/1309 pass on 3 platforms (CI 47503679509); red: args tests could not build without src/args.rs, all 6 cli_args scenarios failed on the skeleton (exit 0, empty stderr); escape stub until T-082; TS-1264 directory check runs after the pure parse step (ADR-007 rule 2: no I/O in it)" }
---

# C001-T-078 — CLI argument parsing, option flags and usage errors

## Intent

Parse the flag set of C001-IF-004 with `lexopt` (C001-ADR-007) in a pure function to `CliArgs` or a
`UsageError`: model, permission mode (bypass only with the opt-in flag), tool rules checked as
C001-IF-004 "Rule values" states, max turns, working directory; reject unknown flags and invalid
values with exit code 2 and the ERR-CLI texts before any SDK call; `-h` and `-V` exit 0; help text
tested against the synopsis.

- **Interfaces:** C001-IF-004 "Synopsis" (with "Rule values"), "Exit codes"; C001-IF-011 §2 "Star check before the grammar"; errors.md §4.
- **ADRs:** C001-ADR-007 (rule 2 as amended on 2026-12-02 for Q-clistarrule-01).
- **Rule values (Q-clistarrule-01, 10-spec questions-log Round 21):** an `--allowed-tools` value whose tool-name part (the text before the first `(`, or the whole value) holds a `*` skips `PermissionRule::from_str` and reaches `allowed_tools` unchanged, where the SDK ignores it with warning ERR-DIAG-005 (C001-REQ-0720); every other `--allowed-tools` value and every `--disallowed-tools` value is parsed, and a value that does not parse is a usage error naming the flag. The two new rows of C001-TS-1282 (`--disallowed-tools "Web*"`, `--allowed-tools "Bash(echo ))"`) are usage errors that end before any request, so they run here.
- **Scenarios this task runs:** the usage errors that end before any request: C001-TS-1254, C001-TS-1255, C001-TS-1262, C001-TS-1264, C001-TS-1282 and C001-TS-1309. For every flag of the scenarios below, the parse step is checked here by unit test only: the flag value reaches its `CliArgs` field unchanged.
- **Scenarios run elsewhere:** the flag scenarios that need a real run cannot run here, because the closure of this task (C001-T-037, C001-T-077) holds no single-turn run. Each runs in the first task whose `depends_on` closure has every part (`60-test-plan.md` §8, "A scenario runs where all its parts exist"), in `crates/oxigent-it/tests/cli_args.rs` as an extension of C001-TC-079:
  - C001-T-079 (a single-turn run, the user settings file, the built-in tools, exit 0 on success; the max-turns limit of C001-T-029 through the edge C001-T-029 → C001-T-079): C001-TS-1250, C001-TS-1251, C001-TS-1256, C001-TS-1261;
  - C001-T-081 (the denial list of the `json` result): C001-TS-1259;
  - C001-T-087 (the stderr report of an error result and the failed-run exit status of C001-REQ-1231 and C001-REQ-1232; the approval prompt and the no-terminal deny of C001-T-085, C001-REQ-1233; project context through the edge C001-T-073 → C001-T-087): C001-TS-1252, C001-TS-1253, C001-TS-1257, C001-TS-1258, C001-TS-1260, C001-TS-1263, C001-TS-1335.
- **Size:** M (6 scenarios and the unit test of the parse step; sizing rule of `10-strategy.md` §6).
- **DoD:** C001-DOD-012.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/args.rs` › parse step, `CliArgs`, `UsageError` | Pure function, no I/O |
| add | `crates/oxigent-cli/src/help.rs` › help and version text | Hand-written from the synopsis |
| add | `crates/oxigent-cli/tests/args.rs` › unit and property tests | Every flag, grouped short flags, `--flag=value`, `--`, non-UTF-8 on Windows; the parse step for the flag values of the scenarios run elsewhere (model `test-model-1m`, mode `bypassPermissions` with the opt-in flag, allowed-tools `Read`, `Bash(make)` and `Web*`, disallowed-tools `Read` and `Bash(make)`, max turns `2`, output format `json`, a working directory), each reaching its `CliArgs` field unchanged; the unit test of the parse step for the rule values of C001-IF-004 "Rule values" (no scenario of its own, C001-TC-079): `*`, `Web*` and `Web*(x` under `--allowed-tools` give no `UsageError` and reach `allowed_tools` unparsed and unchanged; under `--disallowed-tools`, `*` parses and `Web*` and `Web*(x` give a `UsageError` naming the flag |
| add | `crates/oxigent-it/tests/cli_args.rs` › binary tests | Exit codes and stderr texts of C001-TS-1254, C001-TS-1255, C001-TS-1262, C001-TS-1264 and C001-TS-1309, and every row of C001-TS-1282, the rows `--disallowed-tools "Web*"` and `--allowed-tools "Bash(echo ))"` included. C001-T-079, C001-T-081 and C001-T-087 add the scenarios run elsewhere (Intent) to this file |

## Preconditions

- C001-T-037 and C001-T-077 done.

## Step outline (no production code)

1. Implement the parse step with `lexopt`; values are case-sensitive.
2. Map flags to options: model (C001-REQ-1221), mode (C001-REQ-1222), bypass opt-in check (C001-REQ-1223), rules (C001-REQ-1224), max turns at least 1 (C001-REQ-1225), working directory (C001-REQ-1226). For `--allowed-tools` only, run the star check of C001-IF-004 "Rule values" first, the same test as C001-IF-011 §2 on the same text: a `*` in the tool-name part passes the value through unparsed; otherwise, and for every `--disallowed-tools` value, call `PermissionRule::from_str` and turn a parse error into a usage error naming the flag (C001-REQ-1235). Pass every value to its option unchanged.
3. Build ERR-CLI-001 messages in clap's layout with values escaped through the escape function of C001-T-082 (stub until then); exit 2 (C001-REQ-1235).
4. Compare `--help` output with the synopsis in a test.
5. Write the unit test of the parse step for `*`, `Web*` and `Web*(x` under both flags, and the C001-TS-1282 rows in `cli_args.rs`.
6. Write the parse-step unit tests for the flag values of the scenarios run elsewhere (Targets row of `args.rs`); leave their binary runs to the tasks named in the Intent.

## Verification

- `cargo test -p oxigent-cli`
- `cargo test -p oxigent-it --test cli_args`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)
- [ ] The unit test of the parse step passes for `*`, `Web*` and `Web*(x` under `--allowed-tools` and `--disallowed-tools`
- [ ] The parse-step unit tests pass for the flag values of the scenarios run elsewhere
- [ ] Progress reported
