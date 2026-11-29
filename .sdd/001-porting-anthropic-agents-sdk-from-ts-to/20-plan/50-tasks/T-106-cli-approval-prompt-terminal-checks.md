---
id: "C001-T-106"
title: "Approval prompts end to end: escaping, typed-ahead discard and restore sequence"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: todo
depends_on: [C001-T-085]
implements: [C001-REQ-1242, C001-REQ-1244, C001-REQ-1248]
satisfies_ac: []
verified_by: [C001-TS-1301, C001-TS-1302, C001-TS-1304, C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327, C001-TS-1333]
components: [C001-COMP-015]
risk_refs: [C001-RISK-016]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-106 — Approval prompts end to end: escaping, typed-ahead discard and restore sequence

## Intent

Prove at the binary level that the approval prompt of C001-T-085 applies the escaping of C001-T-082
and the input discard and restore sequence of C001-T-083: a hostile tool input or tool name shows
visible escapes, a typed-ahead line or partial line never answers the prompt, and every prompt that
follows terminal-state-setting output starts with the restore sequence. These scenarios need the
prompt and the conversation loop, so they cannot run in C001-T-082 or C001-T-083.

- **Interfaces:** C001-IF-004 "Escaping of untrusted text", "Terminal input", "Terminal state".
- **Test cases:** extends C001-TC-084 (`crates/oxigent-it/tests/cli_escape.rs`: C001-TS-1301, C001-TS-1302, C001-TS-1304) and C001-TC-085 (`crates/oxigent-it/tests/cli_terminal.rs`: C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327, C001-TS-1333).
- **DoD:** C001-DOD-012.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-it/tests/cli_escape.rs` › approval-prompt escaping tests | C001-TS-1301, C001-TS-1302, C001-TS-1304 |
| modify | `crates/oxigent-it/tests/cli_terminal.rs` › approval-prompt input and terminal-state tests | C001-TS-1311, C001-TS-1312, C001-TS-1326, C001-TS-1327, C001-TS-1333 |
| modify | `crates/oxigent-cli/src/prompts/permission.rs` › prompt preamble | Only if a test shows a missing call to the escape wrapper, the discard or the restore writer |

## Preconditions

- C001-T-085 done (and through it C001-T-082, C001-T-083 and C001-T-084).

## Step outline (no production code)

1. Write the three escaping scenarios with the pty harness; check the raw bytes of standard error, not only the rendered text.
2. Write the typed-ahead and partial-line scenarios; type with the harness delays while `sleep 2` runs.
3. Write the restore-sequence scenarios, including two prompts from one response (C001-TS-1333).
4. Fix any missing preamble call in the permission prompt; no other production change belongs here.

## Verification

- `cargo test -p oxigent-it --test cli_escape`
- `cargo test -p oxigent-it --test cli_terminal`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)
- [ ] Progress reported
