---
id: "C001-T-080"
title: "CLI piped input as the prompt"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-079]
implements: [C001-REQ-1236, C001-REQ-1237, C001-REQ-1238]
satisfies_ac: []
verified_by: [C001-TS-1283, C001-TS-1284, C001-TS-1285, C001-TS-1286, C001-TS-1287, C001-TS-1288]
components: [C001-COMP-015]
risk_refs: []
estimate: S
report: { commit: "53096e2", completed_at: 2026-12-05, notes: "src/stdin.rs bounded read (10 485 760 bytes, one more read so an endless stream ends; blank input is no text); piped text alone is the prompt, with an argument text + blank line + argument; above the limit ERR-CLI-004 'error: standard input exceeds 10 MiB' exit 3 before any request; cli_piped.rs TS-1283..1288 pass on 3 platforms (CI 47514045296); red: 5 of 6 failed on the T-079 binary (TS-1286 already passed: the prompt argument was used alone); invalid UTF-8 in piped input is decoded lossily (spec silent)" }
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
