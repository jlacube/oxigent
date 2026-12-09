---
id: "C001-T-049"
title: "Process groups, Job Objects and process-tree termination"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-003, C001-T-048]
implements: [C001-REQ-0502, C001-REQ-0518, C001-NFR-002, C001-NFR-015]
satisfies_ac: []
verified_by: [C001-TS-0505, C001-TS-0534, C001-TS-0535, C001-TS-0551]
components: [C001-COMP-016]
risk_refs: [C001-RISK-005, C001-RISK-020]
estimate: L
report: { commit: 94d995a, completed_at: 2026-12-01, notes: "process-wrap runner with group/job stop, 500 ms grace and group probe; process-tree scenarios green on Linux, macOS, Windows" }
---

# C001-T-049 — Process groups, Job Objects and process-tree termination

## Intent

Spawn every Bash command and key-helper run through `process-wrap` (C001-ADR-003) in its own
process group (Unix) or Job Object with kill-on-close (Windows), with an empty standard input and
the session environment overlay, and terminate the whole tree on stop: SIGTERM plus SIGCONT, 500 ms
grace, SIGKILL, emptiness by probing the group; on Windows terminate the job and wait until empty.

- **Interfaces:** C001-IF-012 §9.
- **ADRs:** C001-ADR-003. Residual risks recorded in architecture §6.1 "Host machine resources" by C001-T-100 (Q-specrev-01): `setsid` or `setpgid` escape, uninterruptible sleep, no Unix group clean-up when the host dies; they go to the parity notes.
- **Job Object assignment (C001-T-003 outcome, `docs/dependencies.md` C001-ADR-003 section; architecture §6.1):** `process-wrap` 11.0.0 starts the child suspended, assigns it to the job and then resumes it, so no child escapes the job; the start handshake row of `10-strategy.md` §5 is not applied and C001-REQ-0502 (empty standard input) is unaffected. `killpg` is `nix::sys::signal::killpg` with feature `signal` (nix 0.32.0).
- **DoD:** C001-DOD-005, C001-DOD-015 (feeds), C001-DOD-030.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/process/runner.rs` › spawn and stop | `process-wrap` tokio wrapper; kill-on-drop |
| add | `crates/oxigent-core/src/process/unix.rs` › group signals and probe | `nix::sys::signal::killpg` |
| add | `crates/oxigent-core/tests/process_tree.rs` › tests | Children killed, stopped child, SIGTERM-ignoring child, empty stdin |

## Preconditions

- C001-T-003 (process-wrap behaviour verified) and C001-T-048 done.

## Step outline (no production code)

1. Spawn with empty standard input (C001-REQ-0502) and the environment from C001-T-034.
2. Unix stop: SIGTERM and SIGCONT to the group, wait 500 ms, SIGKILL, reap, probe with signal 0 until empty.
3. Windows stop: terminate the job; wait for no active process.
4. Report the call ended only when the tree is empty (C001-REQ-0518).
5. Tests start a shell with two sleeping children and assert all PIDs are gone within 1 s; include a stopped child and a child ignoring SIGTERM (C001-ADR-003 follow-up 2).

## Verification

- `cargo test -p oxigent-core --test process_tree`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows with Git Bash (C001-DOD-005)
- [ ] Residual risks are recorded in `docs/parity-notes.md`
- [ ] On Windows, a test shows that a grandchild started by the command's first statement is inside the job (suspended start, per the C001-T-003 outcome)
- [ ] Progress reported
