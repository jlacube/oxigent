---
id: "C001-T-087"
title: "CLI session flags, exit codes and standard-error reporting"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-069, C001-T-079, C001-T-081, C001-T-082]
implements: [C001-REQ-1227, C001-REQ-1228, C001-REQ-1229, C001-REQ-1230, C001-REQ-1231, C001-REQ-1232]
satisfies_ac: []
verified_by: [C001-TS-1265, C001-TS-1266, C001-TS-1267, C001-TS-1268, C001-TS-1269, C001-TS-1270, C001-TS-1271, C001-TS-1272, C001-TS-1273, C001-TS-1274, C001-TS-1275, C001-TS-1308, C001-TS-1325, C001-TS-1320, C001-TS-1321, C001-TS-1334]
components: [C001-COMP-015]
risk_refs: []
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
- **DoD:** C001-DOD-012.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/exit.rs` › outcome-to-exit-code mapping | Table of C001-IF-004 |
| add | `crates/oxigent-cli/src/diagnostics.rs` › stderr diagnostics sink | Escaped values |
| add | `crates/oxigent-it/tests/cli_sessions.rs` › binary tests | Every scenario |

## Preconditions

- C001-T-069, C001-T-079, C001-T-081 and C001-T-082 done.

## Step outline (no production code)

1. Map `--continue` (C001-REQ-1227) and `--resume` (C001-REQ-1228) to the SDK options; report no session (C001-REQ-1229).
2. Map outcomes to exit codes (C001-REQ-1230, C001-REQ-1231); an SDK error before a run, ERR-CFG-021 included, exits 3 (ERR-CLI-003; C001-TS-1334).
3. Install a diagnostics sink that writes warnings and errors escaped to standard error through the wrapper type of C001-T-082 (C001-REQ-1232).
4. Add C001-TS-1320 and C001-TS-1321.

## Verification

- `cargo test -p oxigent-it --test cli_sessions`
- `cargo test -p oxigent-it --test cli_escape`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)
- [ ] Progress reported
