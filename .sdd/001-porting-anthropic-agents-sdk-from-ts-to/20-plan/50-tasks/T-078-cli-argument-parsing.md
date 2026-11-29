---
id: "C001-T-078"
title: "CLI argument parsing, option flags and usage errors"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-037, C001-T-077]
implements: [C001-REQ-1221, C001-REQ-1222, C001-REQ-1223, C001-REQ-1224, C001-REQ-1225, C001-REQ-1226, C001-REQ-1235]
satisfies_ac: []
verified_by: [C001-TS-1250, C001-TS-1251, C001-TS-1252, C001-TS-1253, C001-TS-1254, C001-TS-1255, C001-TS-1256, C001-TS-1257, C001-TS-1258, C001-TS-1259, C001-TS-1260, C001-TS-1261, C001-TS-1262, C001-TS-1263, C001-TS-1264, C001-TS-1282, C001-TS-1309]
components: [C001-COMP-015]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-078 — CLI argument parsing, option flags and usage errors

## Intent

Parse the flag set of C001-IF-004 with `lexopt` (C001-ADR-007) in a pure function to `CliArgs` or a
`UsageError`: model, permission mode (bypass only with the opt-in flag), tool rules via
`PermissionRule::from_str`, max turns, working directory; reject unknown flags and invalid values
with exit code 2 and the ERR-CLI texts before any SDK call; `-h` and `-V` exit 0; help text tested
against the synopsis.

- **Interfaces:** C001-IF-004 "Synopsis", "Exit codes"; errors.md §4.
- **ADRs:** C001-ADR-007.
- **DoD:** C001-DOD-012.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/args.rs` › parse step, `CliArgs`, `UsageError` | Pure function, no I/O |
| add | `crates/oxigent-cli/src/help.rs` › help and version text | Hand-written from the synopsis |
| add | `crates/oxigent-cli/tests/args.rs` › unit and property tests | Every flag, grouped short flags, `--flag=value`, `--`, non-UTF-8 on Windows |
| add | `crates/oxigent-it/tests/cli_args.rs` › binary tests | Exit codes and stderr texts |

## Preconditions

- C001-T-037 and C001-T-077 done.

## Step outline (no production code)

1. Implement the parse step with `lexopt`; values are case-sensitive.
2. Map flags to options: model (C001-REQ-1221), mode (C001-REQ-1222), bypass opt-in check (C001-REQ-1223), rules (C001-REQ-1224), max turns at least 1 (C001-REQ-1225), working directory (C001-REQ-1226).
3. Build ERR-CLI-001 messages in clap's layout with values escaped through the escape function of C001-T-082 (stub until then); exit 2 (C001-REQ-1235).
4. Compare `--help` output with the synopsis in a test.

## Verification

- `cargo test -p oxigent-cli`
- `cargo test -p oxigent-it --test cli_args`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)
- [ ] Progress reported
