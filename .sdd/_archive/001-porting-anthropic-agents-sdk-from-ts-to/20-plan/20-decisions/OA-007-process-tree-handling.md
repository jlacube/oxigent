---
id: "C001-OA-007"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-007 — Process-group and Job Object handling for Bash process trees

## Problem

The process runner (C001-COMP-016) spawns every Bash command and key-helper run (C001-REQ-0207).
On stop it must terminate the whole process tree before the call is reported as ended. Stop
means interrupt, cancel or timeout (C001-REQ-0505, C001-REQ-0518). The mechanism is fixed by
C001-IF-012 §9:

- **Unix:** the shell starts in its own process group; stop sends SIGTERM to the group, waits 500 ms,
  then sends SIGKILL to the group.
- **Windows:** the shell runs in a Job Object with kill-on-close; stop terminates the job.
- **Both:** the call is reported ended only after the group or job is empty.

C001-NFR-002 bounds the time from interrupt or cancel to the exit of the last process at 1 s, on
all three platforms (Q-nfr-01). The runner works on the caller's tokio runtime (C001-CON-15).

**Binding constraints.**

- No `unsafe` in workspace crates (C001-CON-16, Principle 2). `std` offers
  `CommandExt::process_group` on Unix and `CommandExt::creation_flags` on Windows as safe APIs.
  Sending a signal to a group, creating a Job Object, assigning a process to it and terminating it
  need a vetted dependency.
- Minimal, permissive, maintained dependencies (Principle 7, forbidden list, C001-NFR-005).
- MSRV floor 1.89 (C001-NFR-010, C001-CON-17); Linux, macOS and Windows (C001-NFR-015).

**Key finding for the "own" candidates.** `windows` and `windows-sys` are bindings, not safe
wrappers. Their Win32 functions (`CreateJobObjectW`, `AssignProcessToJobObject`,
`TerminateJobObject`, `ResumeThread`) are `unsafe fn`. An own Windows implementation on them
therefore puts `unsafe` into a workspace crate, which C001-CON-16 rules out. On Unix, `nix` and
`rustix` do offer safe group signalling.

**Race to avoid on Windows.** A process assigned to a job after it has started can create children
before the assignment, and those children are outside the job. The robust pattern starts the
shell suspended, assigns it, then resumes its main thread. Resuming needs a thread handle and a
Win32 call that `std` does not expose.

**Out of scope.** Shell discovery (C001-REQ-0519 to C001-REQ-0523), the environment overlay and the
`pwd -P` channel of C001-IF-012 §9 (see the note in the ADR), and an OS sandbox (RC-28, later).

**Evidence.** C001-R-003 §G: `process-wrap` 11.0.0 (Apache-2.0 OR MIT, updated 2026-11-24, about
18 M recent downloads, "spawn processes in a group or session or job", used by `rmcp`). Other facts
come from the analyst's general knowledge and are marked "to verify".

## Criteria
| Criterion | Weight (%) |
|---|---|
| Correct tree termination: no escape through the spawn race, group or job emptiness observable, within C001-NFR-002 | 35 |
| Safe-code and interface compliance (C001-CON-16, C001-IF-012 §9) | 15 |
| Light, maintained, permissive dependencies (Principle 7) | 20 |
| Low implementation and maintenance effort | 15 |
| tokio integration: async spawn, wait and kill without blocking the runtime | 15 |

## Candidates
- **A. `process-wrap`** — the `tokio1` command wrapper with the process-group wrapper on Unix, the
  Job Object wrapper on Windows (from memory: spawned suspended, assigned, then resumed; to verify)
  and kill-on-drop. Group signalling and the emptiness probe on Unix use `nix`, which
  `process-wrap` already depends on there (to verify).
- **B. Own on `std` + `nix` (Unix) + `windows-sys` (Windows)** — `process_group(0)` and `killpg` on
  Unix; Job Object creation, suspended spawn, assignment, resume and termination written against
  the raw Win32 bindings.
- **C. Own on `std` + `nix` (Unix) + `win32job` (Windows)** — `win32job` is a small safe wrapper
  for Job Objects (create, kill-on-close limit, assign a process by handle, list process IDs; to
  verify). Without a safe resume call, the shell is assigned after it starts.
- **D. Process-table walk with `sysinfo`** — on stop, enumerate the descendants of the shell by
  parent process ID and kill each, on every OS; no group and no job.
- **E. "Do less" on Windows: `taskkill /T /F`** — process group with `nix` on Unix; on Windows, run
  `taskkill /PID <pid> /T /F` as a child process at stop time, with no Job Object.

## Scores
| Candidate | Correct termination | Safe and interface compliance | Light dependencies | Low effort | tokio integration | Weighted |
|---|---|---|---|---|---|---|
| A. `process-wrap` | 5 | 5 | 3 | 4 | 5 | 4.45 |
| B. Own, `nix` + `windows-sys` | 5 | 1 | 5 | 2 | 4 | 3.80 |
| C. Own, `nix` + `win32job` | 3 | 4 | 4 | 3 | 4 | 3.50 |
| D. `sysinfo` walk | 2 | 2 | 2 | 4 | 3 | 2.45 |
| E. `taskkill` on Windows | 2 | 2 | 5 | 4 | 3 | 3.05 |

Justifications:

- **A.** Correctness 5: race-free job assignment and waiting for the job to empty are what the
  wrapper exists for (to verify on the current version). On Unix, the leader is reaped and the
  group probed with signal 0 until it is empty; the kernel does not reuse a process-group ID while
  any member remains. Compliance 5: safe API, and exactly the mechanism of C001-IF-012 §9.
  Dependencies 3: `process-wrap` plus `nix` on Unix and the `windows` crate on Windows (a large
  crate, compiled with only the features needed), plus small helpers (to verify with
  `cargo tree`). Effort 4: the 500 ms escalation and the emptiness probe are own code. tokio 5:
  native tokio wrapper.
- **B.** Correctness 5: full control. Compliance 1: the Windows half needs `unsafe` in a workspace
  crate, against C001-CON-16. Dependencies 5: `nix` and `windows-sys` only. Effort 2: the suspended
  spawn needs the shell's main thread found and resumed through raw Win32 calls. tokio 4: waiting
  on the job needs a completion port or a blocking task.
- **C.** Correctness 3: the shell is assigned after it starts, so a child it creates in that window
  escapes the job. The window is small (Git Bash start-up and `.bashrc` come first) but real.
  Emptiness is observable through the job's process list. Compliance 4: safe API, but assignment
  takes a raw handle value. Dependencies 4: small crate; its maintenance state and licence are to
  verify. Effort 3. tokio 4.
- **D.** Correctness 2: orphans re-parented to init (Unix) or whose parent has exited (Windows)
  drop out of the walk, and processes forked during the walk are missed. Compliance 2: not the
  mechanism of C001-IF-012 §9. Dependencies 2: `sysinfo` is large. Effort 4. tokio 3.
- **E.** Correctness 2: the tree walk of `taskkill` misses orphans, risks process-ID reuse and gives
  no emptiness signal; starting `taskkill` costs tens of milliseconds of the 1 s budget. Compliance
  2: no Job Object, against C001-IF-012 §9. Dependencies 5. Effort 4. tokio 3.

Arithmetic (weights 0.35, 0.15, 0.20, 0.15, 0.15): A = 1.75 + 0.75 + 0.60 + 0.60 + 0.75 = 4.45;
B = 1.75 + 0.15 + 1.00 + 0.30 + 0.60 = 3.80; C = 1.05 + 0.60 + 0.80 + 0.45 + 0.60 = 3.50;
D = 0.70 + 0.30 + 0.40 + 0.60 + 0.45 = 2.45; E = 0.70 + 0.30 + 1.00 + 0.60 + 0.45 = 3.05.

## Sensitivity

A leads the best presentable alternative, C, by 0.95. Even if verification showed that
`process-wrap` assigns after spawn (correctness 3, A = 3.75), A would still lead C. C overtakes A
only if the dependency weight rose above about 60 %, which is not plausible. B would come within
0.05 of A (4.40 against 4.45) only if C001-CON-16 were revised to allow a scoped `unsafe` module.
In that case the tie-breaker still favours A: no `unsafe` to own, and an upstream maintainer for
the Win32 details.

## Presented
1. A. `process-wrap` (recommended) — 4.45
2. C. Own on `std` + `nix` + `win32job` — 3.50

Only two candidates are presentable: B, D and E each break a constraint or the approved interface.

## Recommendation

**A. `process-wrap`**: it delivers the C001-IF-012 §9 mechanism on both OS families through safe
APIs, with race-free job assignment and native tokio support, for one permissive and widely used
dependency. No near tie: the margin to C is 0.95.

## Rejected
- B. Own on `nix` + `windows-sys` — `windows-sys` functions are `unsafe fn`, so the Windows half
  breaks C001-CON-16 (would need a spec revision and a Principle 2 justification).
- D. `sysinfo` process-table walk — misses orphans and processes forked during the walk, and is
  not the process-group or Job Object mechanism of C001-IF-012 §9.
- E. `taskkill /T /F` on Windows — no Job Object (C001-IF-012 §9), misses orphans and gives no
  emptiness signal for C001-REQ-0518.
