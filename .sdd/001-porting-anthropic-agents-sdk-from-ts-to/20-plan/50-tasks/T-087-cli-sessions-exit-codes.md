---
id: "C001-T-087"
title: "CLI session flags, exit codes and standard-error reporting"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-069, C001-T-073, C001-T-079, C001-T-081, C001-T-082, C001-T-085]
implements: [C001-REQ-1227, C001-REQ-1228, C001-REQ-1229, C001-REQ-1230, C001-REQ-1231, C001-REQ-1232]
satisfies_ac: []
verified_by: [C001-TS-1265, C001-TS-1266, C001-TS-1267, C001-TS-1268, C001-TS-1269, C001-TS-1270, C001-TS-1271, C001-TS-1272, C001-TS-1273, C001-TS-1274, C001-TS-1275, C001-TS-1308, C001-TS-1325, C001-TS-1320, C001-TS-1321, C001-TS-1334, C001-TS-1253, C001-TS-1257, C001-TS-1335, C001-TS-1252, C001-TS-1258, C001-TS-1260, C001-TS-1263, C001-TS-1292, C001-TS-1211, C001-TS-1306]
components: [C001-COMP-015]
risk_refs: [C001-RISK-031]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-087 — CLI session flags, exit codes and standard-error reporting

## Intent

Continue the most recent session with `--continue`, resume a session by ID with `--resume`, fail
when there is no session to continue or resume, map outcomes to the exit codes of C001-IF-004 (0 on
success, non-zero per failure kind), and write every error and warning, escaped, to standard error.

- **Interfaces:** C001-IF-004 "Exit codes", "Output"; errors.md §4.
- **Escaped reporting (C001-T-082):** C001-TS-1320 (skipped-entry warning) and C001-TS-1321 (error report on standard error next to the raw `json` record) are written here, in `crates/oxigent-it/tests/cli_escape.rs`, because they need this task's stderr sink and the `json` format of C001-T-081.
- **Proxy-value error (C001-TS-1334 under C001-AC-1231.1; C001-REQ-0239, Q-proxyscheme-01):** a proxy variable that is not an `http` or `https` URL, the scheme-less value of O-3 included (Q-proxyscheme-03), fails the SDK start with ERR-CFG-021; the app writes `error: <variable>: the value is not an http or https URL (ERR-CFG-021)` on standard error without the value and exits with status 3, the start-error status of C001-IF-004 (ERR-CLI-003), not with the failed-run status; standard output stays empty and no request is sent.
- **Unattended runs (from C001-T-078; Q-clistarrule-01, 10-spec questions-log Round 21):** C001-TS-1253 (an Edit call without a terminal per permission mode), C001-TS-1257 (`--allowed-tools "Bash(make)"` without a terminal) and C001-TS-1335 (`--allowed-tools "Web*"` without a terminal: exactly one `warning: ` line naming `Web*`, the WebFetch call denied with the no-terminal message, one permission denial, exit status 0) run here, in `crates/oxigent-it/tests/cli_args.rs` as the C001-T-087 extension of C001-TC-079. They need the unattended handler of C001-T-085 (C001-REQ-1233), this task's stderr sink and exit-code mapping, and the denial list of the result in the `json` format of C001-T-081; C001-T-087 is the first task whose closure has all of them, through the added dependency on C001-T-085.
- **Other flag scenarios from C001-T-078** (same file, same test case):
  - C001-TS-1252 (`--model no-such-model`, the mock answers HTTP 404 `not_found_error`): the API error text on standard error and the failed-run exit status, from this task's error report and exit-code mapping (C001-REQ-1231, C001-REQ-1232);
  - C001-TS-1258 (`--disallowed-tools Read` with a terminal): no approval prompt on standard error, which is meaningful only once the prompt of C001-T-085 exists, and one denial for `Read` in the `json` result of C001-T-081; runs under the `pty` harness;
  - C001-TS-1260 (`--max-turns 2`, `--allowed-tools Read`, `--output-format json`): exactly two requests, subtype `error_max_turns` in the `json` result and the failed-run exit status; the limit of C001-T-029 reaches this task through C001-T-079;
  - C001-TS-1263 (`--cwd <home>/work` started from `<home>/elsewhere`, without a terminal): the environment block names `<home>/work`, the first request holds the `CLAUDE.md` text of that folder, and the Bash call runs on the allow rule of its `.claude/settings.local.json`, the folder being in the trust record. Project context is built by C001-T-073, which no other CLI task has in its closure; the edge C001-T-073 → C001-T-087 adds it here, beside C001-TS-1266, where the same flag decides which folder's session continues.
- **Moved from C001-T-079 (D-042; Q-t079placement-01, 20-plan questions-log Round 8):** C001-TS-1292 (an error result: empty standard output, a report naming `api_error` and the API text on standard error, the failed-run status) and C001-TS-1211 (an invalid user settings file skipped with a warning naming it) need this task's error report, warning sink and exit-code mapping (C001-REQ-1231, C001-REQ-1232; steps 2 and 3). C001-TS-1306 is listed here for its start-up warning step only, the warning that names the Git Bash path option; its tool-result step stays in C001-T-079, which passes it. All three run in `crates/oxigent-it/tests/cli_single_turn.rs` as C001-T-087 extensions of the C001-T-079 test cases (`60-test-plan.md` §4.6: C001-TC-080, and C001-TC-081 in the `nogitbash_` group for C001-TS-1306). The C001-TS-1306 test is the one C001-T-079 renamed into the `nogitbash_` group before it was reported done (its name starts with `nogitbash_`, `#[cfg(windows)]`, run in `win-nogb`; critic CR-50).
- **Size:** L. With D-042 the list holds 26 entries (25 whole scenarios and the warning step of C001-TS-1306), above the 24-scenario split threshold of the sizing rule of `10-strategy.md` §6. The three added scenarios assert the sink and the mapping that steps 2 and 3 build anyway and add no production code. P-01 kept one L task (Q-t087size-01, 20-plan questions-log Round 9) under the overrun rule of C001-RISK-031, as for C001-T-134 (Q-t134size-01): if the 2 days are used with test cases still failing, stop at a commit boundary and report the task `blocked` with the remaining test cases named; the planner splits them into a follow-up task in C001-M-06, approved at G3 before it starts, and until then their failing tests stay in the suite marked `#[ignore = "<follow-up task ID>"]`.
- **DoD:** C001-DOD-012.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/exit.rs` › outcome-to-exit-code mapping | Table of C001-IF-004 |
| add | `crates/oxigent-cli/src/diagnostics.rs` › stderr diagnostics sink | Escaped values |
| add | `crates/oxigent-it/tests/cli_sessions.rs` › binary tests | Every scenario except the escaped-reporting ones, the `cli_args.rs` ones and the D-042 ones |
| modify | `crates/oxigent-it/tests/cli_args.rs` › binary tests (created by C001-T-078) | C001-TS-1253, C001-TS-1257, C001-TS-1335, C001-TS-1252, C001-TS-1260 and C001-TS-1263 with `mock-api` and no terminal on standard input or standard error; the `warning:` lines of standard error counted for C001-TS-1335; C001-TS-1258 under the `pty` harness with a terminal; a test home with `work/CLAUDE.md`, `work/.claude/settings.local.json` and a trust record holding `work` for C001-TS-1263 |
| modify | `crates/oxigent-it/tests/cli_single_turn.rs` › binary tests (created by C001-T-079) | C001-TS-1292 and C001-TS-1211 with `mock-api`; the warning step of C001-TS-1306 added to its test, which C001-T-079 renamed with the `nogitbash_` prefix (`#[cfg(windows)]`, run in `win-nogb`) |

## Preconditions

- C001-T-069, C001-T-073, C001-T-079, C001-T-081, C001-T-082 and C001-T-085 done.

## Step outline (no production code)

1. Map `--continue` (C001-REQ-1227) and `--resume` (C001-REQ-1228) to the SDK options; report no session (C001-REQ-1229).
2. Map outcomes to exit codes (C001-REQ-1230, C001-REQ-1231); an SDK error before a run, ERR-CFG-021 included, exits 3 (ERR-CLI-003; C001-TS-1334).
3. Install a diagnostics sink that writes warnings and errors escaped to standard error through the wrapper type of C001-T-082 (C001-REQ-1232).
4. Add C001-TS-1320 and C001-TS-1321.
5. Add C001-TS-1253, C001-TS-1257 and C001-TS-1335 to `cli_args.rs`; for C001-TS-1335 assert that the warning ERR-DIAG-005 the SDK emits for the ignored allow rule is the only `warning: ` line and does not change the exit status.
6. Add C001-TS-1252, C001-TS-1258, C001-TS-1260 and C001-TS-1263 to `cli_args.rs`; check the failed-run status against the usage-error status (`<U>` ≠ `<F>`, both non-zero) as the CAP-12 acceptance preamble states.
7. Add C001-TS-1292 and C001-TS-1211 to `cli_single_turn.rs`, and the start-up warning step to the C001-TS-1306 test there (the `#[cfg(windows)]` test whose name starts with `nogitbash_`, renamed by C001-T-079).

## Verification

- `cargo test -p oxigent-it --test cli_sessions`
- `cargo test -p oxigent-it --test cli_escape`
- `cargo test -p oxigent-it --test cli_args`
- `cargo test -p oxigent-it --test cli_single_turn`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012); for C001-TS-1306 the start-up warning step, on `win-nogb`
- [ ] Progress reported
