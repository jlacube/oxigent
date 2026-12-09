---
id: "C001-T-141"
title: "SDK session reading: the reads-only guarantees and the start checks of list_sessions and recent_exchanges"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-140]
implements: [C001-REQ-0940, C001-REQ-0941, C001-REQ-0942, C001-REQ-0943, C001-REQ-0944]
satisfies_ac: []
verified_by: [C001-TS-0970, C001-TS-0971, C001-TS-0972, C001-TS-0973, C001-TS-0974, C001-TS-0975, C001-TS-0977]
components: [C001-COMP-007, C001-COMP-014]
risk_refs: [C001-RISK-011, C001-RISK-030, C001-RISK-034]
estimate: M
report: { commit: e45c618, completed_at: 2026-12-07, notes: "done run ci 47906816674 / 1 (7c09efd, run R): all legs green; session_reads passed on Linux, macOS and Windows, TS-0977 on Linux; fix 442d0b9 (lock_watch via #[path]); no red on product code: red-first met by TS-0974 (no seam) and the recorded test-bug failures" }
---

# C001-T-141 — SDK session reading: the reads-only guarantees and the start checks of list_sessions and recent_exchanges

## Intent

Finish the two session-reading functions of C001-T-140 with what makes them safe to call at any
time: they create, change and delete nothing, never take, test or wait for a session lock, and run
no session-start check beyond their own two, so they need no credential, load no settings and call
no trust handler. The two checks they do run are built here: a storage directory that cannot be
resolved (no option, no home directory) and a primary working directory that is gone.

- **Split:** the second half of the CAP-09 scenarios of the two functions, C001-TC-119 of
  `60-test-plan.md` §4.8 (C001-T-140, "Split"): 7 scenarios since C001-TS-0977 (critic CR-129,
  10-spec questions-log Round 52).
- **Interfaces:** C001-IF-001 §10 (error table and "Neither function runs the session-start
  checks…"); C001-IF-010 §1 (storage directory created on the first write only), §4 "Listing"
  items 1 and 2, §5 "Readers that take no lock"; errors.md ERR-STO-001, ERR-CFG-004.
- **Placement:** every part the scenarios need is in the closure: the functions (C001-T-140), an
  open `Client` that holds a session and a resume (C001-T-069, an earlier milestone), the settings
  sources, the trust handler and the diagnostics sink of C001-TS-0973 (C001-M-02 and C001-M-03).
- **Child processes:** C001-TS-0971 (second row) and C001-TS-0973 run their holder or their call in
  a child process, which is this test binary re-run with an exact test-name filter and a child-mode
  environment variable, as the kill-and-resume child of `crates/oxigent-it/tests/resume.rs` is
  (C001-T-069, sweep SW-B-11); the test process's own environment is never changed (CAP-09
  conventions).
- **Concurrency test:** C001-TS-0972 runs 200 resumes against 200 reads of each function in the
  default test job. It is a functional test, not an NFR timing loop, so it has no `#[ignore]` and
  its name holds no `nfr_loop` (`handoff.md`, rule "NFR loop test names (Q-slownfr-01)"); each
  resume closes its `Client` before the next.
- **Home-resolver seam:** C001-TS-0974 (`@unit`) runs below the system boundary, as C001-TS-0948
  does in `start.rs` (`prepare_with` and its injected resolver): the reading code resolves the
  storage directory through an injectable home resolver.
- **Lock watch of C001-TS-0977 (`@linux`; critic CR-129):** the check with a certain outcome that
  no read opens a lock file. The watch needs inotify, which the standard library does not offer and
  which needs `unsafe` through `libc` (C001-CON-16). The workspace already pins `nix` 0.32
  (C001-ADR-003, C001-ADR-008), whose `nix::sys::inotify` module is a safe wrapper behind the crate
  feature `inotify`. This task adds a Linux-only dev-dependency entry of `oxigent-it`
  (`[target.'cfg(target_os = "linux")'.dev-dependencies]`, the workspace `nix` with the feature
  `inotify`) and a small helper in `crates/oxigent-it/tests/support/` (a watch with `IN_OPEN` on
  one directory, its recorded file names read without blocking), shared with C001-TS-1382 of
  C001-T-142 and declared by each test file that uses it (Targets; Q-t141deviation-01). No new crate is added, so the rule "No `unsafe` code" of `handoff.md` needs no
  architect note; the feature is a new use of a pinned crate, recorded in `docs/dependencies.md`
  as C001-T-003 recorded the other `nix` features (`10-strategy.md` §5, row "Any crate: API or
  feature names differ"). If the pinned `nix` has no such feature or its module needs `unsafe`, the
  failed check has no §5 row: mark the task `blocked` and tell the architect (`handoff.md`, rule
  "To verify" items). The test adds the watch after the transcripts and the two empty lock files
  are written and before the first call, reads it after the second call returns, and fails on any
  event whose name ends with `.lock`; the opens of the transcripts are allowed.
- **File modes in the snapshot (critic CR-129):** the file-tree snapshot records, besides path,
  kind, size, content and modification time, the file mode of each entry on Linux and macOS
  (`std::os::unix::fs::PermissionsExt`, no crate), so a read that changes a mode fails
  C001-TS-0970. Access times are not compared. The snapshot lives in the `session-files` helper
  of `oxigent-it`, so C001-T-142 reuses it for C001-TS-1366.
- **Evidence under D-055 (Q-d055evidence-01, 20-plan questions-log Round 24, "First all-green
  run"):** until C001-T-142 lands, the `args.rs` help test is red on every test leg and cargo stops
  before `oxigent-it` on Linux and macOS, so the Linux and macOS runs of its tests, C001-TS-0977
  (`@linux`) among them, have no CI evidence before then. This task is reported `done` in the first `ci` run after C001-T-142 lands
  in which every leg is green and its tests passed on Linux, macOS and Windows, recorded by run
  ID; no dedicated run is needed. No run with a red leg counts as its evidence. While D-052 is
  open, "every leg" means every blocking leg, not the job `test-windows-cli`; this task's tests are
  no `cli_*` targets, so they stay in the blocking legs (Q-d052windows-01, 20-plan questions-log
  Round 27; `handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 4).
- **DoD:** C001-DOD-009 (C001-TS-0974 as a unit test of the code it names; C001-TS-0977 on Linux).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent/src/sessions.rs` › start checks of both functions | The storage directory resolved through an injectable home resolver (`Error::Storage`, ERR-STO-001, path `~/.oxigent`, source of kind NotFound, when no option and no home directory); the primary working directory captured at `build()` checked first (`Error::Config`, option `cwd`, `DirectoryNotFound`, ERR-CFG-004) with no diagnostic; no other check of C001-IF-001 §3 runs; `#[cfg(test)]` test of C001-TS-0974, four rows |
| modify | `crates/oxigent-core/src/store/reading.rs` › file access | No call of `store/dir.rs` › `create_private_dir`, `open_lock_file` or any lock function; no repair of a cut final line. Module tests compare the directory tree before and after a read for each outcome (readable, cut final line, unreadable, no transcript, a lock file of a closed session present) |
| modify | `crates/oxigent-it/src/session_files.rs` › file-tree snapshot | Snapshot of a directory tree before and after a call: path, kind, size, content, modification time and, on Linux and macOS, file mode; access times not compared; used by C001-TS-0970 here and C001-TS-1366 in C001-T-142 |
| modify | `crates/oxigent-it/Cargo.toml` › Linux dev-dependencies | `[target.'cfg(target_os = "linux")'.dev-dependencies]` with the workspace `nix` and the feature `inotify`; no new crate |
| add | `crates/oxigent-it/tests/support/lock_watch.rs` › inotify watch (Linux only) | A watch with `IN_OPEN` on one directory and the file names of its recorded events, through `nix::sys::inotify`; shared by C001-TS-0977 and C001-TS-1382. Not declared in `tests/support/mod.rs`: the `oxigent` crate's tests include that module through `#[path]` and have no `nix` dev-dependency (Q-t141deviation-01, 20-plan questions-log Round 30; 442d0b9). Each test file that uses the watch declares it itself (next row; C001-T-142 for C001-TS-1382) |
| add | `crates/oxigent-it/tests/session_reads.rs` › C001-TC-119 | Tests of C001-TS-0970 to C001-TS-0973, C001-TS-0975 and C001-TS-0977 (`#[cfg(target_os = "linux")]`) against the public functions, with the transcript-writing helper of C001-T-140, the snapshot, the lock watch and the child mode of the two child-process scenarios. The file declares the lock watch as a module under `#[cfg(target_os = "linux")]` with `#[path = "support/lock_watch.rs"]` (442d0b9) |
| modify | `docs/dependencies.md` › `nix` | The `inotify` feature, its use (test-only, Linux) and the check that its module is safe on the pinned version |

## Preconditions

- C001-T-140 has all its commits on the branch, and its tests pass locally on the implementer's
  platform and in every CI leg that reaches them (a consequence of Q-d055-01, option A, 20-plan
  questions-log Round 24; critic CR-99). Its `done` report waits for the first all-green `ci` run
  after C001-T-142 lands, which this task comes before, so this task cannot wait for it
  (`handoff.md`, rule "D-055 order and evidence (20-plan questions-log Round 24)", points 2 and
  3). This start rule waives no red leg.

## Step outline (no production code)

1. Check that the pinned `nix` offers the `inotify` feature with a safe module, record it in
   `docs/dependencies.md`, and add the Linux dev-dependency entry and the lock-watch helper.
2. Write the tests of the 7 scenarios first; record which fail on the code of C001-T-140.
3. Build the two start checks with the home-resolver seam, the working-directory check before the
   storage lookup, so that C001-TS-0975 fails with ERR-CFG-004 although the transcript of S1 exists
   in another project.
4. Check the reader's file access against the Targets row and add its module tests.
5. Build the file-tree snapshot (file modes on Linux and macOS) and the child mode; run
   C001-TS-0970 for its eight rows, C001-TS-0971 for both holders with the `try_lock` check and a
   10 s deadline per call, C001-TS-0973 in a child whose environment holds the invalid base URL and
   proxy value and no credential, and C001-TS-0977 on Linux with the lock watch.
6. Run the tests on Linux, macOS and Windows.

## Verification

- `cargo test -p oxigent sessions`
- `cargo test -p oxigent-core store::reading`
- `cargo test -p oxigent-it --test session_reads` (on Linux it includes C001-TS-0977)
- `cargo tree -p oxigent-it -e features -i nix@0.32.0` on Linux shows the `inotify` feature; `Cargo.lock` gains no package

## Done when

- [ ] C001-TS-0970 to C001-TS-0973 and C001-TS-0975 pass against the public functions on Linux, macOS and Windows (C001-TC-119; C001-DOD-009)
- [ ] C001-TS-0977 passes on Linux: the watch records the opens of the transcripts and no `IN_OPEN` of a `.lock` file (C001-DOD-009)
- [ ] The snapshot compares file modes on Linux and macOS, and `docs/dependencies.md` records the `inotify` feature of `nix`; no crate is added to `Cargo.lock`
- [ ] C001-TS-0974 passes as a unit test of the facade's reading code through the home-resolver seam
- [ ] C001-TS-0972 passes with 200 resumes and no session-in-use error on each platform, and its name holds no `nfr_loop`
- [ ] The reader's module tests of file access pass: no outcome changes the directory tree
- [ ] The `done` report names, by run ID, the first `ci` run after C001-T-142 lands in which every leg is green and this task's tests passed on Linux, macOS and Windows (Q-d055evidence-01)
- [ ] Progress reported
