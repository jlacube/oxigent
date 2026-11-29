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
- **Windows CLI variants (C001-ADR-011 rules 3 and 5; plan critic CR-13):** the `nfr` job of C001-T-102 runs with `shell: bash`, which is Git Bash on `windows-latest`; a process started from it inherits "ignore Ctrl+C", so CTRL_C_EVENT would never reach the binary and the CLI Ctrl+C variant would look like a latency breach. This task therefore runs the `nfr002_latency` step on the Windows leg as its own Windows-only step with `shell: pwsh`; the bash step stays for Linux and macOS, and `nfr008_kill` keeps the job default. Git Bash stays installed, so the Bash tool of the test still finds it. On Windows both CLI variants run in ConPTY mode (rule 3), and the harness preflight of C001-T-077 runs before the CLI Ctrl+C variant, so a misconfigured step shell fails with a message naming the inherited flag instead of a latency figure (rule 5, C001-RISK-028). C001-T-102 is done and is not reopened; this task changes the step it created.
- **DoD:** C001-DOD-015.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/nfr002_latency.rs` › SDK and CLI variants | Process existence checked by PID; Windows CLI variants in ConPTY mode; the Ctrl+C preflight of C001-T-077 before the CLI Ctrl+C variant |
| modify | `.github/workflows/ci.yml` › job `nfr`, step `nfr002_latency` | A Windows-only step (`if: runner.os == 'Windows'`) with `shell: pwsh`; the bash step stays for Linux and macOS (C001-ADR-011 rule 5) |

## Preconditions

- C001-T-051, C001-T-088 and C001-T-102 (`nfr` job) done; through C001-T-088, C001-T-077 (harness, ConPTY mode, preflight).

## Step outline (no production code)

1. Script a Bash call that starts two sleeping children; wait until both PIDs exist.
2. Variants: SDK interrupt, SDK cancel, CLI Ctrl+C, CLI termination signal. On Windows run both CLI variants through the harness in ConPTY mode; run the Ctrl+C preflight before the CLI Ctrl+C variant and stop with its message when it fails.
3. Measure to the later of last message and last PID exit; 50 runs each; report the maximum.
4. Split the `nfr002_latency` step of the `nfr` job: a Windows-only step with `shell: pwsh` and the existing bash step for Linux and macOS; the job picks up the target once the file exists; archive the report.

## Verification

- `cargo test -p oxigent-it --test nfr002_latency --release`
- The Windows leg of the `nfr` job log shows the `nfr002_latency` step running under `pwsh` and the preflight passing before the CLI Ctrl+C variant

## Done when

- [ ] The maximum of every variant is ≤ 1 s on each platform (C001-DOD-015)
- [ ] The `nfr` job runs `nfr002_latency` on all three platforms instead of its skip notice
- [ ] The Windows leg runs `nfr002_latency` from PowerShell (`shell: pwsh`), the CLI variants in ConPTY mode, and the preflight passes before the CLI Ctrl+C variant
- [ ] Progress reported
