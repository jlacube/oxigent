---
id: "C001-ADR-003"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-003 — Process-group and Job Object handling for Bash process trees

## Context and problem

The process runner (C001-COMP-016) runs every Bash command (C001-COMP-012) and key-helper run
(C001-COMP-010, C001-REQ-0207). On interrupt, cancel or timeout it must terminate the whole process
tree before the call is reported ended (C001-REQ-0505, C001-REQ-0518). C001-IF-012 §9 fixes the
mechanism: a process group with SIGTERM, a 500 ms grace period and SIGKILL on Unix; a Job Object
with kill-on-close, terminated on stop, on Windows; the call ends only when the group or job is
empty. C001-NFR-002 allows at most 1 s from the interrupt to the exit of the last process
(Q-nfr-01), measured on Linux, macOS and Windows with Git Bash.

C001-CON-16 forbids `unsafe` in workspace crates. `std` covers only part of the job:
`CommandExt::process_group` is safe, but signalling a group, and creating, assigning and
terminating a Job Object, are not in `std`. On Windows, `windows` and `windows-sys` expose those
calls as `unsafe fn`, so they do not count as safe wrappers. Without a decision, the implementer
would either write `unsafe` Win32 code against the constraint or accept a spawn-then-assign race
that lets children escape the job.

## Considered options

Analysis: [OA-007](OA-007-process-tree-handling.md) (C001-OA-007), five candidates. Presented:

1. **`process-wrap`** (4.45) — tokio command wrapper with process-group (Unix), Job Object
   (Windows) and kill-on-drop wrappers; Apache-2.0 OR MIT; used by `rmcp` (C001-R-003 §G).
2. **Own on `std` + `nix` + `win32job`** (3.50) — safe APIs, but the shell is assigned to its job
   after it starts, so a child created in that window escapes.

Rejected in OA-007: own on `windows-sys` (the Windows half needs `unsafe`, against C001-CON-16), a
`sysinfo` process-table walk and `taskkill /T /F` (both miss orphans and are not the mechanism of
C001-IF-012 §9).

## Decision outcome

- **Status:** accepted
- **Date:** 2026-11-28
- **Decider:** P-01
- **Question:** Q-proctree-01, Round 1 of the [20-plan questions log](../questions-log.md)
- **P-01's answer (verbatim):** "process-wrap (Recommended)"

Chosen: **`process-wrap` with its tokio wrapper**, used only inside C001-COMP-016:

- **Unix:** the process-group wrapper and kill-on-drop. Stop sends SIGTERM and then SIGCONT to the
  group (a stopped member would otherwise not act on SIGTERM), waits up to 500 ms, then sends
  SIGKILL. Emptiness is observed by reaping the shell and probing the group with signal 0 until
  it reports no member; group signals and the probe go through `nix`'s safe `killpg`.
- **Windows:** the Job Object wrapper with kill-on-close and kill-on-drop. Stop terminates the job;
  the wait completes when the job has no active process.

The candidate gives the exact mechanism of C001-IF-012 §9 through safe APIs, with race-free job
assignment and native tokio support. The margin over the next presentable candidate is 0.95, so
there is no near tie.

**`unsafe`:** none in the project's code. The Win32 and signal calls stay inside `process-wrap`,
`nix` and the `windows` crate; C001-CON-16 binds workspace crates only.

## Consequences

- **Good:** one mechanism for the Bash tool and the key helper; trees stay contained even when a
  future panic or drop path skips the explicit stop (kill-on-drop). Worst-case stop latency on Unix
  is the 500 ms grace period plus reaping, which leaves about 400 ms of the C001-NFR-002 budget for
  closing the message stream. On Windows the job is terminated at once.
- **Bad:** `process-wrap` brings the `windows` crate on Windows (large; compiled with the job,
  threading and process features only) and `nix` on Unix. Its major version has moved often
  (11.0.0 in C001-R-003), so upgrades need review.
- **Residual risks** (to record in the parity notes and architecture.md §6.1 at the next spec
  revision):
  - On Unix, a command that calls `setsid` or `setpgid` leaves the group and survives the stop.
  - A process in uninterruptible sleep cannot be killed within the bound.
  - If the host process itself dies abruptly, Unix process groups are not cleaned up; Windows jobs
    are, through kill-on-close.
- **Components:** C001-COMP-016 (owner), C001-COMP-012 and C001-COMP-010 (users).
- **Constraints:** C001-CON-16 (met), C001-CON-15 (async on the caller's runtime), C001-CON-12 (no
  `process-wrap` type in any public signature), C001-CON-17 (MSRV floor).
- **Shared Unix crate:** `nix` is in the tree through `process-wrap`, so C001-ADR-008 and
  C001-ADR-010 use the same `nix` for their Unix calls. The direct `nix` dependency must use the
  same major version as `process-wrap`'s, to keep `cargo deny`'s duplicate check clean.
- **Open point outside this decision** (for the conductor): C001-IF-012 §9 has the shell's
  epilogue write `pwd -P` to file descriptor 3, "a pipe read by the runtime".
  - On Unix, giving a child an extra descriptor at number 3 needs `CommandExt::pre_exec`
    (`unsafe`) or a crate that wraps it; `process-wrap` does not offer this, to the analyst's
    knowledge.
  - On Windows, a native parent cannot reliably pass a descriptor 3 to an MSYS2 (Git Bash) child.
  - A safe alternative, such as a per-command temporary file named in an environment variable,
    changes C001-IF-012 §9 and needs a spec revision.
- **Follow-up tasks:**
  1. C001-NFR-002 integration test, 50 runs per variant and platform.
  2. Tests for a stopped child (SIGSTOP before the stop) and a child that ignores SIGTERM.
- **Follow-up actions, to verify** (no web access during this decision):
  - the current `process-wrap` version, licence and `rust-version` against the project MSRV;
  - its feature names (tokio wrapper, process group, job object, kill-on-drop);
  - that its Job Object wrapper starts the child suspended, assigns it, resumes it, and waits until
    the job is empty;
  - whether it exposes signal delivery to the group on Unix (otherwise `nix::sys::signal::killpg`
    is called directly);
  - the `nix` and `windows` versions it pulls, with `cargo tree` and `cargo deny check`, and the
    RustSec status of each.

## Verification outcome (C001-T-003)

Source: C001-T-003 (commit 6f4bc33), `docs/dependencies.md`, section "C001-ADR-003". Pinned:
`process-wrap` 11.0.0 (Apache-2.0 OR MIT, `rust-version` 1.88), `nix` 0.32.0 and `windows` 0.62.2,
one version of each in the graph, with no RustSec advisory. Every check passed and no fallback was
applied, so the decision stands.

- **Job Object assignment.** On Windows, `process-wrap` creates the child with
  `CREATE_SUSPENDED`, assigns it to the job, then resumes its threads, so no code of the child
  runs before the assignment. The start handshake of the `10-strategy.md` §5 row is not needed,
  and C001-REQ-0502 (empty standard input) is unaffected. A probe on Windows terminated a `cmd`
  process tree and found the job empty within 4 ms, with no `unsafe` code in the caller.
- **Pinned names** (§5, row "API or feature names differ"; no decision change): the tokio wrapper
  feature is `tokio1`. The features used are `tokio1`, `job-object`, `kill-on-drop` and
  `process-group`, with default features off.
- **Conditions for the runner** (C001-COMP-016, C001-T-049):
  - kill-on-close is set only when `KillOnDrop` is registered together with `JobObject`, so the
    runner always registers both;
  - the runner never calls `JobObjectChild::into_inner()`, which deliberately leaks the job
    handle.
- **Unix.** Group signals go through `ChildWrapper::signal`, which calls `killpg`. The signal-0
  emptiness probe calls `nix::sys::signal::killpg(pgid, None)` directly, as the decision planned,
  because `Signal::try_from(0)` fails. `process-wrap` reaps only the runner's own children, so the
  probe loop stays necessary for reparented grandchildren.
- **Residual risks** of "Consequences": recorded in architecture.md §6.1 by the spec revision of
  C001-T-100 (Q-specrev-01). The "Open point outside this decision" (file descriptor 3) is closed
  by Q-bashcwd-01: the directory report goes through a per-command temporary file (C001-IF-012
  §9).
