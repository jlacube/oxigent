---
id: "C001-T-090"
title: "NFR-002 interrupt and cancel latency test for the SDK and the CLI"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-051, C001-T-088, C001-T-102]
implements: [C001-NFR-002, C001-REQ-0137, C001-REQ-0140, C001-REQ-0518, C001-REQ-1234, C001-REQ-1239]
satisfies_ac: []
verified_by: [C001-TS-01071, C001-TS-01077, C001-TS-0534, C001-TS-1280, C001-TS-1289]
components: [C001-COMP-003, C001-COMP-016, C001-COMP-015]
risk_refs: [C001-RISK-020, C001-RISK-021]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-090 — NFR-002 interrupt and cancel latency test

## Intent

Measure, 50 runs per variant and platform, the time from interrupt or cancel to the later of the
last stream message and the exit of the last process of a Bash command's tree (a shell with two
children sleeping 60 s), through the SDK and through the CLI app's Ctrl+C and termination-signal
paths.

- **NFR:** C001-NFR-002 (≤ 1 s maximum per variant and platform).
- **DoD:** C001-DOD-015.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/nfr002_latency.rs` › SDK and CLI variants | Process existence checked by PID |

## Preconditions

- C001-T-051, C001-T-088 and C001-T-102 (`nfr` job) done.

## Step outline (no production code)

1. Script a Bash call that starts two sleeping children; wait until both PIDs exist.
2. Variants: SDK interrupt, SDK cancel, CLI Ctrl+C, CLI termination signal.
3. Measure to the later of last message and last PID exit; 50 runs each; report the maximum.
4. Run on Linux, macOS and Windows with Git Bash through the `nfr` job of C001-T-102, which picks up the `nfr002_latency` target once the file exists; archive the report.

## Verification

- `cargo test -p oxigent-it --test nfr002_latency --release`

## Done when

- [ ] The maximum of every variant is ≤ 1 s on each platform (C001-DOD-015)
- [ ] The `nfr` job runs `nfr002_latency` on all three platforms instead of its skip notice
- [ ] Progress reported
