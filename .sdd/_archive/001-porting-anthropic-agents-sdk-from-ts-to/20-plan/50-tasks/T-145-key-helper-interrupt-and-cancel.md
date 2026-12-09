---
id: "C001-T-145"
title: "Key helper: an interrupt or cancel ends the run and its process tree (D-057, Q-helperinterrupt-01)"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-030, C001-T-049, C001-T-050]
implements: [C001-REQ-0243]
satisfies_ac: [C001-AC-0243.1]
verified_by: [C001-TS-02101, C001-TS-02102, C001-TS-02103, C001-TC-123]
components: [C001-COMP-003, C001-COMP-010, C001-COMP-014, C001-COMP-016]
risk_refs: [C001-RISK-020]
estimate: M
report: { commit: bea2bce, completed_at: 2026-12-08, notes: "commits d7dad5d bea2bce (retry.rs, Q-t145retry-01); red first 4/7 (TS-02101 x3, TS-02103 query row); TS-02102 x2 and TS-02103 session row passed before the change on Windows (the rerun's token, as the task expected) but failed on Linux and macOS until bea2bce; done run ci 47943301759 / 1 on 39befd0 all green (Linux, macOS, Windows, coverage, msrv, semver)" }
---

# C001-T-145 — Key helper: an interrupt or cancel ends the run and its process tree

## Intent

A key-helper run has no time limit (Q-helpertimeout-01), and on Windows a helper that reads the
console waits with no input once C001-T-146 starts it off the runtime's console. This task makes an
interrupt of a `Client` turn, or a cancel of a query or a `Client` session, stop a key-helper run in
progress: its process tree is terminated as a Bash command's is, the turn ends only after the tree
is gone, and it ends with the outcome of C001-REQ-0243.

- **Decision:** Q-helperinterrupt-01 (10-spec questions-log Round 54, "Interrupt ends it"; spec
  critic CR-142).
- **Design:** architecture §6.2, the Round 54 entry. It names two gaps in the code:
  - the setup hook runs before `Pending::begin_turn` registers the turn's token, so
    `Client::interrupt` during setup returns at once (`session/pending.rs` › `Pending::interrupt`);
  - the facade runs the setup attempts under a fresh token that nothing cancels
    (`crates/oxigent/src/start.rs` › `HelperHook::run`), which a cancel does not reach either.

  The rerun of C001-REQ-0208 already runs under the request's token, a child of the turn's
  (`SwappableClient::send`); this task checks that its stop also waits for the tree.
- **Interfaces:** C001-IF-001 §14 (interrupt and cancel rows); C001-IF-012 §9 "Console on
  Windows", item 5, and "Process tree"; the turn state machine (`SettingUp --> Ending : interrupt`,
  `10-spec/40-domain/state-machines.md` §1).
- **Order:** before C001-T-146, so that no commit starts a key helper off the console without a way
  to end its run (C001-REQ-0242 Rationale). It does not depend on the mechanism of C001-ADR-013
  (that ADR, "Tasks").
- **Design points settled by the plan** (no ADR, no public API change):
  - **Turn-start seam.** `oxigent_core::session::TurnStart::turn_start` gains the turn's
    cancellation token as a parameter. The trait lives in `oxigent-core`, an implementation crate
    with no stability promise (Q-crates-01, 10-spec questions-log Round 1), and only the facade
    implements it (`start.rs` › `TurnHooks`, `ReloadHook`, `HelperHook`). No signature of
    C001-IF-001 or C001-IF-002 changes, so the signature sheets and the `semver` job see no change.
  - **A stopped run is no failed attempt.** C001-COMP-010 reports a run stopped by the token as an
    outcome of its own, distinct from the failed attempt of C001-REQ-0210 (non-zero status or no
    output). C001-REQ-0243 already rules that no further attempt follows, so the attempt count does
    not matter for it. The interrupted turn's errors list describes the interrupt during the key
    helper's run, as C001-REQ-0145 requires for a `turn_setup_failed` turn. It never names a helper
    failure and never holds the helper's output (C001-REQ-0210, C001-NFR-003).
- **DoD:** C001-DOD-002 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/session/pending.rs` › `Pending::begin_turn`, `Pending::interrupt` | The turn's token exists and is registered from the start of the turn's setup, so an interrupt during setup cancels it |
| modify | `crates/oxigent-core/src/session/mod.rs` › `TurnStart::turn_start` and the turn engine's setup step | The seam takes the turn's token as a parameter (Intent, "Turn-start seam") and hands it to the setup hook. A setup that ends because the token was cancelled ends the turn in state `Ending` with result subtype `error_during_execution` and terminal reason `turn_setup_failed`; the user message is added neither to the history nor to the transcript (C001-REQ-0145) |
| modify | `crates/oxigent/src/start.rs` › `HelperHook::run`, and the `TurnStart` impls of `TurnHooks` and `ReloadHook` | Runs every setup attempt under a child of the turn's token, not a fresh token, so an interrupt and a cancel of the query or session reach it; the other impls take the new parameter and pass it on |
| modify | `crates/oxigent-core/src/credential/helper.rs` › helper run | Runs the helper under the token it is given. On cancel it stops the tree through the runner's stop (C001-REQ-0518) and returns only after the tree is gone, with the stopped outcome (Intent, "A stopped run is no failed attempt"); no further attempt follows |
| modify | `crates/oxigent-core/src/process/runner.rs` › `run` | Only if the runner has no cancellable run that waits for the tree to be gone; otherwise unchanged |
| modify | `crates/oxigent-model/src/retry.rs` › `Driver::step` (the private retry driver) | Q-t145retry-01 (20-plan questions-log Round 32, "Allow under T-145"): when the token fires during an attempt, the retry layer awaits that attempt, which already ends on the token, instead of dropping it, then records `ModelFailure::Cancelled`. So the rerun of C001-REQ-0208 ends only after the helper's tree is gone (C001-TS-02102, C001-TS-02103 on Linux and macOS). No public API change. Built in bea2bce |
| add | `crates/oxigent/tests/key_helper_interrupt.rs` | C001-TC-123: C001-TS-02101 to C001-TS-02103 |

## Preconditions

- C001-T-030 (interrupt, cancel and drop), C001-T-049 (process-tree stop) and C001-T-050 (key
  helper) done.
- The 10-spec revision for D-057 approved at G2 (done, 2026-12-07), and this plan revision approved
  at G3.
- In the list order of `handoff.md`: after C001-T-144, before C001-T-146 and C001-T-139.

## Step outline (no production code)

1. Write the tests of C001-TC-123 first and record that they fail on the current code: the
   interrupt during setup returns at once and the helper runs on, and the cancel does not reach the
   run.
2. Register the turn's token before the setup hook runs (`pending.rs`). Hand it through the
   turn-start seam to the setup hook (`session/mod.rs`).
3. In `start.rs` › `HelperHook::run`, derive each attempt's token from the turn's token.
4. In `credential/helper.rs`, run the helper under that token. On cancel, stop the tree through
   C001-COMP-016 and wait until it is gone, then return the stopped outcome, which makes no further
   attempt of C001-REQ-0210.
5. In the turn engine, map the stopped outcome before the first request to the `turn_setup_failed`
   result of C001-REQ-0243. Check that the rerun of C001-REQ-0208 under the request's token ends
   with `aborted_streaming` only after its tree is gone, and that a cancel ends the stream with
   `Error::Cancelled` and no result message (C001-REQ-0140).
6. Run the three scenarios on the three platforms, on Windows with Git Bash.

## Verification

- `cargo test -p oxigent --test key_helper_interrupt`
- `cargo test -p oxigent --test key_helper`
- `cargo test -p oxigent-core session::`

## Done when

- [ ] C001-TS-02101 (three rows), C001-TS-02102 (two rows) and C001-TS-02103 (two rows) pass on Linux, macOS and Windows with Git Bash
- [ ] The report records the test-first failure of step 1
- [ ] The existing key-helper tests (`key_helper.rs`, C001-T-050) and the interrupt and cancel tests of C001-T-030 still pass
- [ ] No public signature of `oxigent` or `oxigent-protocol` changed: the signature-sheet check of C001-T-008 and the `semver` job are green
- [ ] A `ci` run on the task's last commit has every blocking leg green (`handoff.md`, rule "D-052 recurrence and the Windows CLI job", point 4)
- [ ] Progress reported
