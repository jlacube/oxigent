---
id: "C001-PLAN-ROLLOUT"
artifact: plan/rollout
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Rollout and rollback

CHG-001 is greenfield: there is no existing user, data or API to migrate. The project is
non-commercial and experimental (C001-CON-11, Q-legal-01), so rollout means tagged pre-releases in
the project repository only. **Nothing is published to crates.io, and no binary is distributed or
announced, before the RK-1 review** of the Commercial Terms (C001-RISK-001). Every crate manifest
carries `publish = false` from C001-T-001 until P-01 records that review's outcome; removing the
guard is a separate decision outside this change.

## Migration steps

No data or configuration migration applies. One implementer builds the milestones strictly in
sequence (Q-staffing-01): the next milestone starts only after this procedure has tagged the
previous one. Each milestone C001-M-01 to C001-M-07 ends with this release procedure, run by the
implementer:

1. Check the milestone exit criterion of `10-strategy.md` §3 on the head of the main branch: every
   test case of the milestone's "Test cases" column of `60-test-plan.md` §8 passes, with the
   extending tasks of the milestone done (the test cases numbered outside the ranges, such as
   C001-TC-105 for C001-M-01, included); every required CI job green on Linux, macOS, Windows and
   the Windows job without Git Bash; and the latest `nfr`, `bench` and `slow-tests` runs green for
   the test cases already implemented.
2. Set the workspace version to the milestone's pre-release: `0.1.0-alpha.1` for C001-M-01 up to
   `0.1.0-alpha.7` for C001-M-07 (semver pre-releases; no stability promise before `0.1.0`).
3. Move the CHANGELOG "Unreleased" entries under that version (DOD-G-05) and update
   `docs/parity-notes.md` with the milestone's parity items (DOD-G-07).
4. Create the annotated tag `v0.1.0-alpha.<n>` on that commit; CI attaches the coverage report, the
   `cargo deny` output and the test reports as build artifacts of the tag (`78-observability.md`).
5. Report the milestone to P-01 with the tag, the evidence links and, from C001-M-02 on, the p95
   values of the `bench` report (C001-T-104, C001-RISK-026). C001-M-01 is complete only with
   C001-T-100 done (spec revision, G2 and G3 approved again, C001-ADR-011 accepted); C001-M-02 is
   complete only with one passing `api-smoke` run against the real API (C001-T-105), its event log
   attached to the tag.
6. After C001-M-07, C001-T-101 archives the change; `0.1.0` (without a pre-release suffix) is only
   tagged by a later publish decision after the RK-1 review.

### C001-M-04 revision pre-release (`v0.1.0-alpha.4.1`)

`v0.1.0-alpha.4` was tagged on 2026-12-02 (merge `bd3ed79`), before the spec revision of that day
(`10-strategy.md` §4.4). The revision re-opened the C001-M-04 exit: the resumed tasks C001-T-018,
C001-T-030, C001-T-046, C001-T-050 and C001-T-051 and the new tasks C001-T-125 to C001-T-132 must be
done before C001-M-05 starts.

**Decision (planner, 2026-12-02):** they ship in their own pre-release, `v0.1.0-alpha.4.1`, not with
C001-M-05. Reasons:

- they change shipped behaviour of the C001-M-04 crates (the `oxigent::Error` conversions, the
  WebSearch error-block rule, the two-form suggestions, the model-table tiers and disabled-thinking
  rule, the exit-code rule after `env`, the key-helper warning text), so the C001-M-04 exit as
  revised needs a tag of its own that P-01 can check and that C001-RB-001 can withdraw on its own;
- the serial-milestone rule (Migration steps, first paragraph) starts a milestone only after the
  previous one is tagged; a C001-M-05 tag that also carried the revision would mix two exits and
  hide a regression of one in the other;
- `0.1.0-alpha.4.1` sorts after `0.1.0-alpha.4` and before `0.1.0-alpha.5` under semver
  pre-release ordering, so `0.1.0-alpha.5` stays the C001-M-05 pre-release and the numbering of
  step 2 is unchanged.

Procedure: steps 1 to 5 above, with the revised C001-M-04 exit of `10-strategy.md` §3 in step 1,
the workspace version `0.1.0-alpha.4.1` in step 2, the CHANGELOG section of that version and the parity notes of the revised requirements in step 3,
and the tag `v0.1.0-alpha.4.1` in step 4. That CHANGELOG section names the schema change of D-014
(Q-streamevent-01): `message.schema.json` accepts `ping` and later stream event types, but not
`error`. The milestone report of step 5 names the revision decisions (10-spec questions-log
Rounds 17 to 26) and the `bench` p95 values. It also states that
defects D-012 and D-013 remain open in this tag and are fixed in C001-M-05 (C001-T-133;
Q-redirfix-01, 20-plan questions-log Round 7). C001-RB-001 applies to this tag as to any other.

### Fix of D-012, D-013 and D-019 to D-041 in `v0.1.0-alpha.5`

The C001-M-05 exit of `10-strategy.md` §3 includes the spec revision for defects D-012, D-013 and
D-019 to D-037 and its Round 39 revision for D-038 to D-041, C001-T-133, C001-T-134 and
C001-T-135, and the closure of every one of these defects. So the C001-M-05 pre-release `v0.1.0-alpha.5` is the first tag whose suggestions approve
Bash calls with redirection or `tee` targets and with leading assignments, and whose Bash analysis
holds the rules of the revision (`10-strategy.md` §4.5). Its CHANGELOG section and milestone report
name the fix and the revision, and in particular the behaviour that users of `v0.1.0-alpha.4.1`
see change: Bash commands that were approved without a prompt now ask (evaluating constructs and
subcommands need an exact allow rule; read-only approval is narrower; git is read-only only in a
normal repository; `>&WORD` with a file name is a checked write), deny and ask rules match more commands, Bash rules that name a redirection are ignored with a warning, and on Windows Git Bash paths without
a drive and `~` follow the session's Git Bash (one extra Git Bash start in a session that meets
such a path or a `~` word). It also names two further changes from the Round 39 revision: a Bash
command with more than 8 nested `case` commands is unparseable and now asks in every mode but
`bypassPermissions` (D-040, C001-IF-011 §4.1); and on Windows, when one line of the session's
mount table fits more than one split, the session has neither mount table nor `HOME`, so Git Bash
paths without a drive and `~` words cannot be resolved, with the outcomes of C001-IF-011 §8 "Git
Bash paths without a drive" item 6 (D-038). It also names the outcomes of the D-023 and D-031 confirmation runs recorded by
C001-T-134. The CLI of C001-M-06 is built on it. No separate tag is needed: the fix changes no
behaviour of a C001-M-05 feature, and C001-RB-001 can withdraw `v0.1.0-alpha.5` as a whole.

### Revision for D-016 to D-018 in `v0.1.0-alpha.5`

Defects D-016 to D-018 (10-spec questions-log Rounds 27 and 28) were raised and answered inside
C001-M-05, before any C001-M-05 tag. So `v0.1.0-alpha.5` is the first tag with sessions, and no
separate tag is needed. Its CHANGELOG section and milestone report name these points:
- the files of a new session (`project.json`, `sessions/`, the session lock and the transcript)
  are created at the first turn's setup. A failure there ends that turn with `turn_setup_failed`,
  and the next turn tries again;
- a session closed or killed before then leaves no transcript and cannot be resumed or forked;
- `Error::Storage` at start covers a storage directory that cannot be resolved and the start
  storage failures of a resumed or continued session (ERR-STO-001; Q-resumestorage-01);
- the revised description of `transcript-record.schema.json` (C001-T-067);
- the kill-injection method of C001-NFR-008 starts after the first reported record.

The milestone report also states whether D-016, D-017 and D-018 are closed.

### C001-M-06 pre-release (`v0.1.0-alpha.6`)

Steps 1 to 5 above apply, with the C001-M-06 exit of `10-strategy.md` §3 in step 1.

**Order of the last steps (D-051, Q-d051-01, Q-slownfr-01).** Steps 2 and 3 are done
(0fcc8bc, on the milestone branch). C001-T-138 comes next, before the step 1 check: the
`slow-tests` job then runs
`cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop`, and the
200-run loop of C001-TS-0906 runs in `nfr` under its `nfr_loop` name. For this tag the step 1 check
reads the milestone branch before the merge, not the head of the main branch: its latest
`slow-tests` run is the run that C001-T-138 dispatched on the milestone branch, or a later one
there, green on the three platforms with C001-TS-0506, C001-TS-0508 and C001-TS-0631 passed and no
`real_api_` or `nfr_loop` test run; its latest `nfr` run is the `nfr` run that C001-T-138
dispatched there, or a later one, green on the three platforms with the renamed loop. The weekly
`slow-tests` runs on `main` still use the old command until #11 merges, so they stay red, as
expected, and do not count for this check. Only then is the milestone pull request (#11) merged and
the tag `v0.1.0-alpha.6` created (step 4). C001-T-138 changes no shipped behaviour, so the
CHANGELOG section of step 3 needs no entry for it.

In step 3, the CHANGELOG section of `0.1.0-alpha.6` names, besides the CLI app itself:
- **The changed compaction order (Q-compactorder-01, 10-spec questions-log Round 40).** In a
  compaction, the status message with the cleared status now comes before the compact-boundary
  message; `v0.1.0-alpha.5` wrote the boundary first. The fix was made in the module of C001-T-074
  by a commit of C001-T-081 (e48a65e), as C001-TS-1219 states. It is a changed behaviour of a
  C001-M-05 feature, so the entry names both orders.
- **How C001-REQ-1248 is evidenced on Windows (D-044).** The restore-sequence scenarios run on
  Linux and macOS only. On Windows, the unit-level checks (4) and (5) of the note under
  C001-TS-1332 stand in for them (C001-DOD-037). The same point goes into `docs/parity-notes.md`,
  with the outcome of the ConPTY probe of C001-T-083 (Q-ctrlwindowsmeasure-01,
  Q-ctrlmeasureprobe-01).
- **How C001-REQ-1242 is evidenced on Windows (D-045).** The ConPTY probe of C001-T-083
  (a2a3d48) passed parts (a) and (c); part (b) showed that ConPTY adds raw control sequences of its
  own to every Windows terminal transcript, and raised D-045. So C001-TS-1301, C001-TS-1302,
  C001-TS-1320 and C001-TS-1321 run on Linux and macOS only. On Windows, the escaping check of the
  note under C001-TS-1321 (unit level, standard error captured by a writer; C001-T-086, C001-T-087
  and C001-T-106), the escape-module tests of C001-TC-084 and C001-TS-1304 stand in for them
  (Q-ctrlwindows-01; C001-DOD-037). The same point goes into `docs/parity-notes.md` beside the
  probe record.
- **The turn-start proxy merge on Windows (C001-T-136).** On Windows, a proxy variable re-applied
  at a turn start now replaces a host variable whose name differs only in letter case (a reloaded
  `HTTPS_PROXY` over a host `https_proxy`), as at session start (C001-REQ-0836, C001-IF-014 §2).
  `v0.1.0-alpha.5` kept the host value in that case. Likewise on Windows, the `env` key of a higher settings
  layer now removes the entries of lower layers whose names differ only in letter case (plan
  critic CR-78). It is a changed behaviour of a C001-M-03 feature, found by the scenario sweep of
  2026-12-06.

The milestone report of step 5 states that D-043, D-044 and D-045 are closed. It names D-045 as
the defect that the ConPTY probe of C001-T-083 (Q-ctrlwindowsmeasure-01, Q-ctrlmeasureprobe-01)
raised, with its answer (Q-ctrlwindows-01, spec G2 cabdf92). It also states that D-050 is closed:
C001-TS-1302 and C001-TS-1328 run as handler unit tests (Q-d050-01; `handoff.md`, rule "Handler
tests of D-050"), and that D-051 is closed (C001-T-138). C001-RB-001 applies to this tag as to any
other.

### C001-M-07 pre-release (`v0.1.0-alpha.7`)

Steps 1 to 5 above apply, with the C001-M-07 exit of `10-strategy.md` §3 in step 1, and these
dated checks (spec G2 065fd8e; scenario sweep 2026-12-06). In step 1, "every required CI job"
holds on the restored configuration: C001-T-139's restoring commit has removed `test-windows-cli`
and brought the `cli_*` targets back into the Windows leg of `test`. After an outside-cause defect
it holds as P-01's ruling states (Q-d052windows-01, 20-plan questions-log Round 27).

- **Preparation day** (steps 1 to 3): run `python3 scripts/ci/msrv_equality.py` (C001-T-095) and
  write its dated line in `docs/release-record.md`: every `rust-version` equals the latest stable
  Rust minus 2 releases (C001-NFR-010, C001-DOD-025). If it does not, raise the declared version
  first, regenerate the compile-fail `.stderr` files under `tests/ui/`
  (`crates/oxigent-it/tests/ui/compile_fail/`, `crates/oxigent/tests/ui/`) on the new declared
  toolchain on Linux, which the `msrv` job compares (C001-T-095, plan critic CR-76), let the `msrv`
  job pass on it, then record the check. The same applies on the tag day when the declared version
  is raised.
- **Tag day** (step 4, before the tag): run the check again and write a second dated line. If a
  stable Rust release came out in between and the check fails, do not tag: raise the declared
  version, let the `msrv` job pass and record both checks again. Confirm that the model-table
  review of C001-T-099 is at most 7 days old; if it is older, repeat it before the tag
  (C001-DOD-035).
- **Real-API spend:** the milestone report names the recorded spend of the C001-M-07 real-API runs
  against the shared $80 ceiling (`oracle/spend-ledger.md`, C001-T-096; C001-RISK-015), and any
  partial report the ceiling caused.
- **Evaluation result:** the report names the C001-DOD-031 outcome of C001-T-111 or C001-T-112, or
  the open defect against C001-NFR-016 that P-01 decides at the implementation gate (C001-T-112
  step 4; a waiver there, C001-T-101).
- **CLI session additions (10-spec questions-log Rounds 48 to 51; C001-T-140 to C001-T-144):**
  alpha.7 is the first tag with the public SDK functions `list_sessions` and `recent_exchanges`
  and the CLI's `--list-sessions` flag, resume display and session line. The CHANGELOG entry of
  C001-T-099 names them. Standard output of every existing run kind and the `json` and JSON-lines
  records are unchanged, and the listing writes only with its new flag. Standard error does change
  against alpha.6 (critic CR-96): a line-based conversation whose session can be resumed now ends
  with the session line, and a `-c` or `-r` run at a terminal in the `text` format now shows the
  resume display before its first turn. A script that reads the last line of standard error, or
  expects it empty, sees these new lines; the CHANGELOG entry names this as a change of standard
  error. The session line names only a session that `--resume` can open: a continued or resumed
  one, or a new one whose transcript can be read back (Q-cliexitid-03). The new published schema
  `schemas/v1/cli-session-list.schema.json` (C001-IF-016) was added by step 1 of C001-T-142 in
  a85f0ac, the first task commit after G3 (`handoff.md`, rule "Schema copies"), and is checked by
  the `metadata` job from that commit on. No migration: the functions read the
  session storage that alpha.5 and alpha.6 already write (C001-IF-009, C001-IF-010), so sessions
  created by earlier pre-releases are listed and shown.
- **First all-green run (D-055):** the milestone report names, by run ID, the first `ci` run
  after C001-T-142 landed in which every blocking leg was green (every job of `ci` except
  `test-windows-cli` while D-052 was open), on which C001-T-093, C001-T-094, C001-T-140 and
  C001-T-141 were reported done (Q-d055evidence-01, 20-plan questions-log Round 24;
  Q-d052windows-01, Round 27; `handoff.md`, rules "D-055 order and evidence (20-plan
  questions-log Round 24)" and "D-052 recurrence and the Windows CLI job", point 4). When that
  run is a green rerun attempt of a run whose blocking leg hung, it is named by "run ID /
  attempt", and the hung attempt is listed with its D-052 record (Q-d052blocking-01, Round 29).
- **Windows CLI evidence (D-052, Q-d052windows-01):** for each of C001-T-142 to C001-T-144, the
  report names by "run ID / attempt" the green attempt of `test-windows-cli` that is the Windows
  evidence of its scenarios in `cli_*` targets. It also lists every hung attempt recorded as D-052
  evidence, with its hang-report artifact. The `oxigent-cli` unit tests (C001-TS-1339, the Windows
  check of C001-TS-1374 for C001-DOD-038) count in the blocking Windows leg of `test`.
- **Windows console of runner starts (D-057; C001-T-145, C001-T-146; C001-ADR-013):** alpha.7 is
  the first tag in which every Git Bash start of the runtime on Windows (Bash commands, key-helper
  runs, the session query) gets a console of its own without a window (`CREATE_NO_WINDOW`), and in
  which an interrupt or cancel ends a key-helper run with its process tree. The CHANGELOG entry of
  C001-T-099 names two visible changes on Windows: a program run by the Bash tool or the key
  helper that reads the console itself (`CONIN$`, for example a password prompt) waits until the
  timeout, the time limit or an interrupt ends it, and its `CONOUT$` text is not shown (C001-IF-012
  §9 "Console on Windows", item 5); and a Ctrl+C at the runtime's console no longer reaches the
  tree directly, which the runtime stops through its job. No API and no output format changes.
  The milestone report names the outcomes of the job check and of the Windows loop of C001-NFR-002
  that C001-T-146 recorded in `docs/dependencies.md`. C001-RB-006 applies when they fail after the
  tag.
- **Windows test evidence (D-052, C001-T-139):** the milestone report says how C001-T-139 ended
  and how D-052 closed (Q-d052recur-01, 20-plan questions-log Round 26), in one of two ways:
  - as fixed: for D-057 it names the cause, the commits of C001-T-145 and C001-T-146, and the
    closing count on its count commit (100 green Windows jobs of the full test step under CPU load,
    each as "run ID / job", with every reset and its cause; Q-winconsole-02, Q-d057count-01); it names the restoring commit that brought the `cli_*` targets back into
    the Windows leg of `test` and removed `test-windows-cli`, and the 10 counted runs on the
    counted-run commit (that restoring commit, or the head after a reset; Q-d055-01,
    Q-d052windows-01), each as "run ID / attempt", that counted under the counted-run rule:
    every job green, both Windows legs included, and no CLI test reaching its harness timeout
    (Q-cievidence-01, Round 22; task file, "Counted runs"; critic CR-111; C001-NFR-015,
    C001-DOD-030);
  - or it names the defect that names a cause outside the repository, P-01's ruling on how CI
    treats it, and the C001-DOD-030 evidence that ruling sets.

  No tag is made while C001-T-139 is stopped by its time box: D-052 is then open. From C001-T-139
  on, both Windows test steps run with `--no-fail-fast`, and a hang after D-052 closed reopens it
  with its hang report (C001-RISK-021).
- **Defects:** D-052 and D-057 (C001-T-139, after C001-T-145 and C001-T-146), D-053 (C001-T-093,
  closed 2026-12-07), D-054 (C001-T-096), D-058 (C001-T-142, closed 2026-12-07) and D-059
  (C001-T-143, Q-d059-01) are closed before the tag, and D-055 since the G3 approval of the D-055 plan revision (Q-d055close-01, 20-plan questions-log
  Round 25; `handoff.md`, rule "D-055 order and evidence", "Closing rule"); the
  D-054 record shows the C001-TS-01015 run with `max_tokens` 16 and without `thinking` on both
  sides (Q-d054-02).

C001-RB-001 applies to this tag as to any other.

## Feature flags

Cargo features and runtime options that change shipped behaviour; their defaults are fixed by the
spec and the ADRs.

| Flag | Default | Purpose |
|---|---|---|
| Cargo feature `test-connector` (`oxigent-model`, forwarded by `oxigent` and `oxigent-cli`) | off | Test-only connection seam override (C001-ADR-009, C001-T-011); the `release-features` step of the `deny` job, switched on by C001-T-092, fails if it is on in a release build |
| Cargo feature `tracing` (`oxigent`) | off | Forwards the diagnostics sink to `tracing` (C001-T-018); without it, nothing is written anywhere without an application sink (C001-REQ-0152) |
| Runtime option `web_fetch_via_proxy` | false | WebFetch page requests use the proxy variables only when the application opts in (C001-REQ-0629, C001-T-063) |
| Manifest guard `publish = false` (every crate) | on | Blocks `cargo publish` until the RK-1 review (C001-T-001) |

## Rollback

| ID | Trigger | Steps | Linked to |
|---|---|---|---|
| C001-RB-001 | A pre-release tag turns out to fail its milestone exit criterion (a CI job red on a platform, a scenario regressed) | Never move or delete the tag. Record the tag as withdrawn in the CHANGELOG with the reason; revert the faulty task commits on the main branch or fix forward; tag the next pre-release number once the exit criterion holds again (for C001-M-04 after `v0.1.0-alpha.4.1`: `v0.1.0-alpha.4.2`) | C001-M-01, C001-M-02, C001-M-03, C001-M-04, C001-M-05, C001-M-06, C001-M-07 |
| C001-RB-002 | A check of C001-T-003, the C001-T-004 or C001-T-103 spike or the C001-T-005 gate fails after a crate was pinned | Revert the pin commit; apply the outcome rule of its `10-strategy.md` §5 row (fallback, or stop and raise to P-01); the architect writes the superseding ADR or C001-ADR-011; C001-T-100 words the affected items for the fallback | C001-T-003, C001-T-004, C001-T-005, C001-T-103, C001-T-100 |
| C001-RB-003 | P-01 rejects the revised spec or one of its items at the G3 re-approval or a later re-opening (G2 was approved again on 2026-11-29; C001-T-100) | Keep the approved wording for the rejected items; mark the dependent tasks (C001-T-011, C001-T-020, C001-T-034, C001-T-039, C001-T-047, C001-T-048, C001-T-052, C001-T-060, C001-T-063, C001-T-064, C001-T-083, C001-T-084, C001-T-087, and the scenario tasks C001-T-115, C001-T-116, C001-T-122 and C001-T-123, as far as they build or test a rejected item) `blocked` with the reason; the planner re-plans those tasks with P-01. C001-T-052 cannot follow the old fd-3 wording without `unsafe` code (C001-CON-16), so it stays blocked until P-01 decides. Under serial milestones C001-M-02 does not start until the rejection is resolved | C001-T-100, C001-T-052 |
| C001-RB-004 | A RustSec advisory or licence problem appears on a pinned crate after a pre-release | Update to a fixed version, or apply the ADR fallback (ring to aws-lc-rs per C001-ADR-001, crossterm_winapi per `10-strategy.md` §5 with a P-01 constraint decision); the weekly audit job (C001-T-102) shows the fix; tag the next pre-release | C001-T-102, C001-T-003 |
| C001-RB-005 | A crate is published to crates.io by mistake (the guard was bypassed) | Run `cargo yank --version <v>` for every published crate at once; tell P-01, who starts the RK-1 review; restore `publish = false` and find why the `metadata` job's guard check (C001-T-002) did not stop it | C001-T-001, C001-T-002 |
| C001-RB-006 | After C001-T-146 landed (on the branch or in a tag), the Windows job no longer empties when a tree ends, the Windows loop of C001-NFR-002 fails, or a user reports a console window per Bash command or a Bash command that misbehaves only off the runtime's console | Raise a defect against C001-T-146 with the evidence (C001-ADR-013 rule 7); do not switch the flag or drop it on the branch without P-01's decision; P-01 chooses candidate B of C001-OA-014 (`DETACHED_PROCESS` through the same wrapper) or a revert of the runner change. A revert re-opens D-057, keeps or restores the split of C001-T-139 (`test-windows-cli`), and voids its closing count; after a tag, C001-RB-001 applies to that tag | C001-T-146, C001-T-139, C001-M-07 |

## Communication

- No public announcement, crates.io page or binary download before the RK-1 review.
- Each pre-release: CHANGELOG entry, parity-notes update and the milestone report to P-01 with the
  tag and evidence links (Migration step 5).
- Spec defects found during implementation go through `sdd defect add` (see `handoff.md`), never
  through code workarounds.
- A withdrawn pre-release (C001-RB-001) or a yanked crate (C001-RB-005) is recorded in the
  CHANGELOG with the reason and the replacement tag.
