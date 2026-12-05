---
id: "C001-T-080"
title: "CLI piped input as the prompt"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: in-progress
depends_on: [C001-T-079]
implements: [C001-REQ-1236, C001-REQ-1237, C001-REQ-1238]
satisfies_ac: []
verified_by: [C001-TS-1283, C001-TS-1284, C001-TS-1285, C001-TS-1286, C001-TS-1287, C001-TS-1288]
components: [C001-COMP-015]
risk_refs: []
estimate: S
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-080 — CLI piped input as the prompt

## Intent

Use piped standard input as the prompt, combine it with a prompt argument in the documented order,
and reject piped input above 10 MiB with the usage error before any SDK call.

- **Interfaces:** C001-IF-004 "Commands"; errors.md §4.
- **DoD:** C001-DOD-012.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/stdin.rs` › piped prompt reader | Bounded read, 10 MiB limit |
| add | `crates/oxigent-it/tests/cli_piped.rs` › binary tests | Every scenario |

## Preconditions

- C001-T-079 done.

## Step outline (no production code)

1. Read piped input when standard input is not a terminal (C001-REQ-1236).
2. Combine with the argument per C001-REQ-1237.
3. Stop reading above 10 MiB and exit with the usage error (C001-REQ-1238).

## Verification

- `cargo test -p oxigent-it --test cli_piped`

## Done when

- [ ] All scenarios in `verified_by` pass against the binary on Linux, macOS and Windows (C001-DOD-012)
- [ ] Progress reported
