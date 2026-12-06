---
id: "C001-T-090"
title: "NFR-002 interrupt and cancel latency test for the SDK and the CLI"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-051, C001-T-088, C001-T-102]
implements: [C001-NFR-002, C001-REQ-0137, C001-REQ-0140, C001-REQ-0518, C001-REQ-1234, C001-REQ-1239]
satisfies_ac: []
verified_by: [C001-TS-0534, C001-TS-1280, C001-TS-1289, C001-TC-092]
components: [C001-COMP-003, C001-COMP-016, C001-COMP-015]
risk_refs: [C001-RISK-020, C001-RISK-021]
estimate: M
report: { commit: 2ff666e, completed_at: 2026-12-06, notes: "Dispatched ci 47682083392 (PR run 47682086422 green): nfr x3 green, 50 runs per variant, 0 repeats, 0 failures. Max ms sdk_interrupt/sdk_cancel/cli_ctrl_c/cli_terminate: Linux 7.0/7.4/9.6/10.3; macOS 31.4/30.0/72.3/32.2; Windows 40.9/39.9/44.4/47.3 (tasklist poll resolution max 47.1 ms, children gone at the first poll). Windows step under pwsh, Ctrl+C preflight passed on all three. Reports nfr002_latency-<os>.json in latency-report artifacts. Local smoke green on Windows (PowerShell). No red run: measures built behaviour." }
---

# C001-T-090 — NFR-002 interrupt and cancel latency test

## Intent

Measure, 50 runs per variant and platform, the time from interrupt or cancel to the later of the
last stream message and the exit of the last process of a Bash command's tree (a shell with two
children sleeping 60 s), through the SDK and through the CLI app's Ctrl+C and termination-signal
paths.

- **NFR:** C001-NFR-002 (≤ 1 s maximum per variant and platform).
- **Windows CLI variants (C001-ADR-011 rules 3 and 5; plan critic CR-13):** the `nfr` job of C001-T-102 runs with `shell: bash`, which is Git Bash on `windows-latest`; a process started from it inherits "ignore Ctrl+C", so CTRL_C_EVENT would never reach the binary and the CLI Ctrl+C variant would look like a latency breach. This task therefore runs the `nfr002_latency` step on the Windows leg as its own Windows-only step with `shell: pwsh`; the bash step stays for Linux and macOS, and `nfr008_kill` keeps the job default. Git Bash stays installed, so the Bash tool of the test still finds it. On Windows both CLI variants run in ConPTY mode (rule 3), and the harness preflight of C001-T-077 runs before the CLI Ctrl+C variant, so a misconfigured step shell fails with a message naming the inherited flag instead of a latency figure (rule 5, C001-RISK-028). C001-T-102 is done and is not reopened; this task changes the step it created.
- **Scenario sweep 2026-12-06:**
  - SW-B-03: C001-TS-01071 and C001-TS-01077 contradict the C001-TC-092 data and leave this task;
    they run in C001-T-030. Of C001-TS-0534 this task runs the interrupt and cancel rows only.
  - SW-B-04: the 50-run loop is `#[ignore = "nfr"]`, so the debug and coverage jobs run only a smoke
    run (one run per variant, not ignored). The `nfr` job runs the loop with `-- --ignored` in both
    of its `nfr002_latency` steps.
  - Q-slownfr-01 (20-plan questions-log Round 20): the 50-run loop's test name contains `nfr_loop`
    and the smoke run's name does not (`handoff.md` rule "NFR loop test names (Q-slownfr-01)"). The
    `slow-tests` job skips it with `--skip nfr_loop` (C001-T-138); the `nfr` steps select the file,
    so they still run it.
  - SW-B-05: on Windows a `tasklist` poll takes longer than 10 ms. The exit time of a process is
    the end of the first poll that no longer lists its PID, an upper bound. Each poll's duration is
    recorded as the resolution, and the report states the tolerance. On Linux and macOS the check is
    `kill(pid, 0)` through `nix`. No new crate and no `unsafe` code (C001-CON-16).
- **Decision rule for a run near 1 s (plan critic CR-75):** the `tasklist` check stays. Each run of
  the 50-run loop is judged on its measured time (interrupt or cancel to the later of the last
  stream message and the end of the poll that found the last PID gone):
  - a run measured at or under 1 000 ms passes;
  - a run measured above 1 000 ms whose measured time minus the duration of its last poll is at most
    1 000 ms is repeated once; the repeat passes at or under 1 000 ms and fails above it;
  - any other run fails.

  The report lists every repeated run with both measurements and the poll durations. The maximum
  of C001-DOD-015 is taken over the passing measurements, a repeat in place of the run it repeats.
  The rule applies on the three platforms; on Linux and macOS a `kill(pid, 0)` poll is short, so a
  repeat is rare there. The smoke run of the debug and coverage jobs checks that the stream ends and
  that every process of the tree exits, without the 1 000 ms threshold.
- **Windows PIDs of the Git Bash children (critic note 3):** under Git Bash, `$!` is an MSYS process
  ID, not a Windows PID, so `tasklist` cannot find it. The Bash command of step 1 writes, for each
  child, the Windows PID that the MSYS runtime gives in `/proc/<$!>/winpid`. It reads that file once
  the child has started `sleep`, and again until two reads agree, so a PID from before the child's
  exec is not kept. Before the interrupt, the test checks with `tasklist /FI "PID eq <pid>"` that each
  Windows PID names a running `sleep.exe`. If it does not, the run fails with a message naming the
  PID lookup, not with a latency figure. On Linux and macOS `$!` is the PID.
- **DoD:** C001-DOD-015.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/nfr002_latency.rs` › SDK and CLI variants | Process existence checked by PID (Unix `kill(pid, 0)`; Windows `tasklist` polls with each poll's duration recorded, SW-B-05); on Windows the children's Windows PIDs read from `/proc/<pid>/winpid` and checked with `tasklist` before the interrupt (critic note 3); the decision rule for runs near 1 s with one repeat (CR-75); Windows CLI variants in ConPTY mode; the Ctrl+C preflight of C001-T-077 before the CLI Ctrl+C variant; the 50-run loop `#[ignore = "nfr"]`, with `nfr_loop` in its test name, beside a smoke run of one run per variant without the threshold and without `nfr_loop` in its name (SW-B-04, CR-75, Q-slownfr-01) |
| modify | `.github/workflows/ci.yml` › job `nfr`, step `nfr002_latency` | A Windows-only step (`if: runner.os == 'Windows'`) with `shell: pwsh`; the bash step stays for Linux and macOS (C001-ADR-011 rule 5); both steps run `cargo test --release -p oxigent-it --test nfr002_latency -- --ignored` (SW-B-04) |

## Preconditions

- C001-T-051, C001-T-088 and C001-T-102 (`nfr` job) done; through C001-T-088, C001-T-077 (harness, ConPTY mode, preflight).

## Step outline (no production code)

1. Script a Bash call that starts two sleeping children and writes their PIDs; on Windows it writes each child's Windows PID from `/proc/<$!>/winpid`, read until two reads agree. Wait until both PIDs exist; on Windows check with `tasklist` that each names a running `sleep.exe`, and fail with a PID-lookup message otherwise.
2. Variants: SDK interrupt, SDK cancel, CLI Ctrl+C, CLI termination signal. On Windows run both CLI variants through the harness in ConPTY mode; run the Ctrl+C preflight before the CLI Ctrl+C variant and stop with its message when it fails.
3. Measure to the later of last message and last PID exit; 50 runs each, in the ignored loop. Judge each run by the decision rule above: pass at or under 1 000 ms; one repeat when the time minus the last poll's duration is at most 1 000 ms; fail otherwise or when the repeat is above 1 000 ms. Report the maximum, every repeat with both measurements and, on Windows, the poll resolution and the tolerance (SW-B-05). Add the smoke run of one run per variant outside the ignored loop; it checks the stream end and the tree exit, with no threshold.
4. Split the `nfr002_latency` step of the `nfr` job: a Windows-only step with `shell: pwsh` and the existing bash step for Linux and macOS; the job picks up the target once the file exists; archive the report.

## Verification

- `cargo test -p oxigent-it --test nfr002_latency --release -- --ignored` (the 50-run loop)
- `cargo test -p oxigent-it --test nfr002_latency` (the smoke run only)
- The Windows leg of the `nfr` job log shows the `nfr002_latency` step running under `pwsh` and the preflight passing before the CLI Ctrl+C variant

## Done when

- [ ] Every run of every variant passes the decision rule (at or under 1 000 ms, or its one repeat at or under 1 000 ms), so the maximum of every variant is ≤ 1 s on each platform (C001-DOD-015); the report lists each repeat with both measurements (CR-75)
- [ ] The `nfr` job runs the 50-run loop of `nfr002_latency` (`-- --ignored`) on all three platforms instead of its skip notice, and the default test jobs run only its smoke run, which checks the stream end and the tree exit without the threshold
- [ ] The 50-run loop's test name contains `nfr_loop` and the smoke run's does not (`handoff.md` rule "NFR loop test names (Q-slownfr-01)"), so `slow-tests` does not run the loop
- [ ] The Windows report states the poll resolution and the tolerance of the exit times (SW-B-05), and the Windows runs poll the children's Windows PIDs from `/proc/<pid>/winpid`, each checked as a running `sleep.exe` before the interrupt (critic note 3)
- [ ] The Windows leg runs `nfr002_latency` from PowerShell (`shell: pwsh`), the CLI variants in ConPTY mode, and the preflight passes before the CLI Ctrl+C variant
- [ ] Progress reported
