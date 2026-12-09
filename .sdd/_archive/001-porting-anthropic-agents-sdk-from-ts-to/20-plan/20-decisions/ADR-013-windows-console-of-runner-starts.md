---
id: "C001-ADR-013"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-013 — Windows: the process runner starts every shell with `CREATE_NO_WINDOW` through `process-wrap`

## Context and problem

Defect D-057, the outside cause of D-052: on Windows, Git Bash starts attached to the console of
the runtime process. The MSYS2 runtime's console master thread of that shell reads the input
records typed at that console, so the CLI app can lose a line typed right after a Bash call. The
approved 10-spec revision (G2, 2026-12-07) requires that no process of these trees is attached to
the runtime's console:

- each Bash command: C001-REQ-0532 (Must);
- each key-helper run: C001-REQ-0242 (Should);
- the session query of C001-IF-011 §8: C001-REQ-0775 (Must).

C001-IF-012 §9 "Console on Windows" gives the rule. Item 2 names `CREATE_NO_WINDOW` as the expected
mechanism and leaves the choice to 20-plan. Architecture §6.2 (D-057 entry) puts the rule in the
process runner (C001-COMP-016), which starts all three. The callers keep their calls: C001-COMP-012,
C001-COMP-010, and the runner itself for the permission engine (C001-COMP-005).

Forces:

- C001-CON-16 forbids `unsafe` code in workspace crates.
- C001-ADR-003 fixed the Windows tree handling: `process-wrap` 11.0.0 with `JobObject` and
  `KillOnDrop`, the shell created suspended, assigned, then resumed (C001-T-003 outcome).
  `JobObject::pre_spawn` sets the command's creation flags itself, so a flag set directly on the
  inner command is replaced and has no effect (architecture §6.2).
- C001-NFR-002 bounds the stop at 1 s on Windows too. A new console brings a console host process,
  and the job must still empty when the tree ends.

Without a decision, the implementer of C001-T-146 would choose the flag and its route alone. The
direct route on the inner command fails silently.

**Form of this record.** This ADR is new; it does not amend or supersede C001-ADR-003.

- C001-ADR-003 is accepted, and accepted ADRs are not rewritten. Its choice still stands
  (`process-wrap`, the Job Object with kill-on-close, the suspended start), and so does its
  verification outcome.
- This decision adds a wrapper and a crate feature on top of it. It has its own question trail
  (Q-winconsole-01, Round 53 of the 10-spec questions log), its own analysis and its own
  verification.
- The record follows the existing practice: C001-ADR-012 recorded a new decision as a new ADR
  rather than editing C001-ADR-005.

The pinned feature list in C001-ADR-003 "Verification outcome" is extended by rule 2 below, and
C001-ADR-003 itself stays unchanged.

## Considered options

Analysis: [OA-014](OA-014-windows-console-of-runner-starts.md) (C001-OA-014), five candidates.
Presented:

1. **`CREATE_NO_WINDOW` through `process-wrap`'s `CreationFlags` wrapper** (4.55): the shell gets a
   console of its own without a window, and its tree inherits it. This is one safe call, adds no
   crate, and keeps the C001-ADR-003 order.
2. **`DETACHED_PROCESS` through the same wrapper** (3.65): the shell has no console. Each console
   program it starts gets a console that Windows or the MSYS2 runtime chooses, possibly with a
   visible window.

Rejected in C001-OA-014:

- a new console with a hidden window: on the stable toolchain the show state needs `unsafe` code,
  against C001-CON-16;
- a pseudo console per start: it breaks the assign-before-run order of C001-ADR-003 and the
  separate pipes of C001-IF-012 §9 item 4;
- `CREATE_NEW_PROCESS_GROUP` only: the tree stays on the runtime's console, against C001-REQ-0532.

## Decision outcome

- **Status:** accepted
- **Date:** 2026-12-07
- **Decider:** P-01, at G3 with the plan revision for D-057 (approved 2026-12-07, commit 3fe6dab). The spec already names the mechanism
  as expected (C001-IF-012 §9 item 2; the G2 Revise row of 2026-12-07 in `change.md`). The decision
  adds no crate and no exception to a constraint, so it needs no separate question.

Chosen: **`CREATE_NO_WINDOW` through `process-wrap`'s `CreationFlags` wrapper.** It meets the
console rule for the whole tree with one safe call in the one place every start goes through. The
suspended start, the job and the pipes stay as C001-ADR-003 verified them. `process-wrap`'s own
test covers this composition in both registration orders. No near tie: A scores at least as high as
B on every criterion, with a margin of 0.90.

Rules fixed by this decision:

1. **One place.** In C001-COMP-016 (`crates/oxigent-core/src/process/runner.rs` › `run`), on
   Windows only (`#[cfg(windows)]`), the runner registers `CreationFlags(CREATE_NO_WINDOW)` on the
   `CommandWrap`, next to `JobObject` and `KillOnDrop`.
   - The registration order does not matter: `process-wrap` merges the flags in either order.
   - Every start of the runner gets the flag: Bash commands, key-helper runs and the session
     query.
   - No caller passes or sets creation flags.
2. **Crate feature.** The `process-wrap` features become `tokio1`, `job-object`, `kill-on-drop`,
   `process-group` and `creation-flags`. Default features stay off.
   - `creation-flags` enables `dep:windows` and the `windows` feature `Win32_System_Threading`.
     `job-object` already enables both, so the graph gets no crate and no `windows` feature.
   - C001-T-146 confirms this with `cargo tree -e features -i windows --target
     x86_64-pc-windows-msvc` and `cargo deny check`, and records the feature line in
     `docs/dependencies.md`.
3. **Flag value.** The runner names the flag as a private `u32` constant `CREATE_NO_WINDOW`
   (`0x0800_0000`, the Win32 value, as in `windows-sys` 0.61.2
   `Win32::System::Threading::CREATE_NO_WINDOW`). `CreationFlags` takes a `u32`, so `oxigent-core`
   takes no direct `windows` or `windows-sys` dependency for it. No `process-wrap` type leaves the
   runner (C001-CON-12).
4. **Only this flag.** The runner sets no other creation flag, for these reasons:
   - `CREATE_NEW_CONSOLE` and `DETACHED_PROCESS` make Windows ignore `CREATE_NO_WINDOW` (Win32
     documentation, to verify);
   - with `CREATE_SUSPENDED`, `process-wrap` would leave the shell suspended (`job_creation_flags`
     resumes only when the caller did not ask for suspension);
   - `CREATE_NEW_PROCESS_GROUP` is not needed, because the tree no longer shares the runtime's
     console.

   Flags are never set on the inner `tokio::process::Command`.
5. **Unchanged** (C001-IF-012 §9 items 3 and 4):
   - the suspended start, the assignment and then the resume;
   - kill-on-close, the stop by terminating the job, and the wait until the job is empty;
   - the empty standard input closed at once (C001-REQ-0502), and the standard output and standard
     error pipes.

   Linux and macOS do not change.
6. **Verification** (C001-T-146, on the Windows runner with Git Bash and the pinned Git for
   Windows):
   1. the six scenarios of C001-TC-124 (C001-TS-0570 to C001-TS-0573, C001-TS-02100,
      C001-TS-07546);
   2. the job empties when the tree ends, the console host process of the shell's console
      included: the C001-TS-0572 test records that process and checks that it is gone when the call
      has ended;
   3. C001-NFR-002: the Windows loop of the `nfr` job (C001-TC-092) passes;
   4. the existing process-tree, Bash, key-helper and session-query tests pass on the three
      platforms.

   The implementer records the outcomes in `docs/dependencies.md` (section "C001-ADR-013") and in
   the C001-T-146 report. The architect appends a "Verification outcome" section to this ADR from
   that report, as for C001-ADR-003. Implementers do not edit ADRs (`handoff.md`, rule "Do not
   change requirements").
7. **Outcome rule.** If check 2 or 3 fails, the implementer raises a defect against C001-T-146
   (`sdd defect add --ref C001-T-146`) and stops the task. The conductor brings the fallback to
   P-01: candidate B of C001-OA-014 through the same wrapper, or a stop. The flag is never switched
   without that decision, because B changes what a user can see (console windows) and depends on
   the MSYS2 runtime.

## Consequences

- **Good:**
  - One safe call in one place covers the three starts of Q-winconsole-01 ("All three"). A later
    caller of the runner gets the rule without code of its own.
  - The tree no longer reads the input records typed at the runtime's console and no longer
    receives its Ctrl+C or Ctrl+Break. The MSYS2 console master thread of D-057 runs against the
    shell's own console, which receives no input. A Ctrl+C at the runtime's console reaches only
    the runtime, which stops the tree through the job (C001-REQ-1239, C001-REQ-0518, C001-REQ-0243).
  - No new crate and no new `windows` feature. The composition with `JobObject` is tested in
    `process-wrap` itself (`tests/tokio_windows/creation_flags_job_object.rs`) and end to end in
    C001-TC-124.
- **Bad:**
  - Each start creates a console and its console host process. This adds start-up time per
    command, to measure in C001-T-146; no NFR bounds the start. The job's emptiness can also wait
    for that host (verification 2 and 3).
  - A program of the tree that reads the console itself (`CONIN$`, for example a password prompt)
    waits until the timeout, the time limit or an interrupt ends the run. Text written to
    `CONOUT$` is not shown. This is the specified behaviour of C001-IF-012 §9 item 5.
  - CI runs Windows Server images. Whether a desktop Windows 11 with a default terminal
    application shows any window for these starts is not checked by CI. No window is expected,
    because the flag creates no console window (to verify by hand if a report shows otherwise).
  - The fix relies on `process-wrap` keeping the `CreationFlags` and `JobObject` composition. An
    upgrade is reviewed as C001-ADR-003 requires, and C001-TC-124 fails if the composition breaks.
- **Components:** C001-COMP-016 (owner); C001-COMP-012, C001-COMP-010 and C001-COMP-005 (users
  through the runner, unchanged calls).
- **Constraints:** C001-CON-16 (met: safe API only), C001-CON-12 (no `process-wrap` type in a
  public signature), C001-CON-15 (unchanged), C001-CON-13 (no new crate dependency).
- **Requirements and scenarios:** C001-REQ-0532, C001-REQ-0242, C001-REQ-0775 (C001-AC-0532.1,
  C001-AC-0242.1, C001-AC-0775.1); C001-TS-0570 to C001-TS-0573, C001-TS-02100, C001-TS-07546
  (C001-TC-124).
- **Risks:** C001-RISK-005 (Windows behaviour of Git Bash), C001-RISK-020 (C001-NFR-002 on
  Windows runners), C001-RISK-021 (CI flakiness while D-052 is open).
- **Tasks:**
  - C001-T-146 applies rules 1 to 6; the architect appends the outcome of rule 6 from its report.
    Its mechanism assumption can now name this ADR.
  - C001-T-139 holds the closing count of D-057 and D-052 (Q-winconsole-02).
  - C001-T-145 (key-helper interrupt) does not depend on this decision.
- **Related decision:** C001-ADR-014 (the console-check helper program of the tests).

## Verification outcome (C001-T-146)

Source: the C001-T-146 report (mailbox impl-0034; commits 74c2230, 64c90c6, ec1f335, d13142a and
9fe074b) and `docs/dependencies.md`, section "C001-ADR-013". The checks of rule 6:

- **Done run:** ci 47956902699 / 1 on d13142a, all green. The 26 console checks of C001-TC-124 pass
  in the blocking Windows step, and the existing tests pass on the three platforms.
- **Crate feature (rule 2):** no new crate and no new `windows` feature. The same 11 `windows`
  features are enabled before and after; `cargo deny check` passes; `Cargo.lock` is unchanged.
- **Job emptying (check 2):** pass. The interrupt row of C001-TS-0572 checks that the shell, both
  probes and the console's `conhost.exe` are gone when the call has ended.
- **C001-NFR-002 on Windows (check 3):** pass. Dispatch 47956972518 / 1 on d13142a, 50 runs per
  variant, none repeated, none failed. Maxima: `sdk_interrupt` 39.5 ms, `sdk_cancel` 38.5 ms,
  `cli_ctrl_c` 57.0 ms, `cli_terminate` 46.2 ms. The `nfr` job is also green on Linux and macOS.
- **Start-up cost** (Consequences, "Bad"): about +40 ms per start, median 150 ms against 109 ms
  (debug build, development machine). No NFR bounds it.

The decision stands; the outcome rule (rule 7) did not apply.

**D-057 and D-052.** The closing count that followed showed a D-052 hang (C001-T-139; mailbox
impl-0036 and impl-0037):

- d057-count 47962695670 / 1 on 84c8808, job 6: C001-TS-1234 hung after its prompt;
- that test starts no Git Bash before its prompt, and the console checks of C001-TC-124 passed in
  every job.

D-057's inferred cause is therefore at most a partial cause of D-052. D-057 stays open until the
closing count of C001-T-139. The cause found later at the CLI's console read (mailbox impl-0049) is
decided in C001-ADR-015.
